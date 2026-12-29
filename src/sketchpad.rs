use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const CLOUD_SAMPLES: usize = 32;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct CloudPoint {
    x: f32,
    y: f32,
    stroke_id: usize,
}

impl CloudPoint {
    fn dist(self, other: Self) -> f32 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

#[derive(Clone, Copy)]
pub struct InkPoint {
    pub x: f32,
    pub y: f32,
    pub pressure: f32,
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedTemplate {
    sym: String,
    name: String,
    cloud: Vec<CloudPoint>,
}

#[derive(Default, Serialize, Deserialize)]
struct TemplateStore {
    templates: Vec<SavedTemplate>,
}

struct SymbolTemplate {
    sym: String,
    name: String,
    cloud: Vec<CloudPoint>,
    user_trained: bool,
}

#[derive(Clone)]
pub struct RecognizedToken {
    pub stroke_indices: Vec<usize>,
    pub x_min: f32,
    pub x_max: f32,
    pub chosen: String,
    pub alternates: Vec<(String, String, f32)>,
}

pub enum StrokeFinishOutcome {
    Committed(Vec<(f32, f32, f32)>),
    Erased(usize),
    Ignored,
}

pub struct PenSketchpad {
    pub open: bool,
    pub popped_out: bool,
    pub continuous_mode: bool,
    pub diagram_mode: bool,
    pub auto_commit_ms: Option<u64>,
    pub strokes: Vec<Vec<InkPoint>>,
    pub redo_stack: Vec<Vec<InkPoint>>,
    pub active_stroke: Vec<InkPoint>,
    pub remote_strokes: Vec<([u8; 3], Vec<InkPoint>)>,
    pub last_pressure: f32,
    pub last_stroke_time: Option<Instant>,
    pub tokens: Vec<RecognizedToken>,
    pub selected_token: Option<usize>,
    pub train_input: String,
    pub train_feedback: Option<String>,
    templates: Vec<SymbolTemplate>,
    user_store: TemplateStore,
}

impl PenSketchpad {
    pub fn new() -> Self {
        let mut templates = build_hott_templates();
        let user_store = load_user_templates();
        for saved in &user_store.templates {
            templates.push(SymbolTemplate {
                sym: saved.sym.clone(),
                name: saved.name.clone(),
                cloud: saved.cloud.clone(),
                user_trained: true,
            });
        }

        Self {
            open: false,
            popped_out: false,
            continuous_mode: true,
            diagram_mode: false,
            auto_commit_ms: None,
            strokes: Vec::new(),
            redo_stack: Vec::new(),
            active_stroke: Vec::new(),
            remote_strokes: Vec::new(),
            last_pressure: 0.65,
            last_stroke_time: None,
            tokens: Vec::new(),
            selected_token: None,
            train_input: String::new(),
            train_feedback: None,
            templates,
            user_store,
        }
    }

    pub fn push_point(&mut self, nx: f32, ny: f32, pressure: f32) {
        let pt = InkPoint {
            x: nx.clamp(0.0, 1.0),
            y: ny.clamp(0.0, 1.0),
            pressure: pressure.clamp(0.15, 1.0),
        };
        let far_enough = self
            .active_stroke
            .last()
            .is_none_or(|prev| (prev.x - pt.x).hypot(prev.y - pt.y) >= 0.005);

        if far_enough {
            self.active_stroke.push(pt);
        }
    }

    pub fn finish_stroke(&mut self) -> StrokeFinishOutcome {
        if self.active_stroke.is_empty() {
            return StrokeFinishOutcome::Ignored;
        }
        let finished = std::mem::take(&mut self.active_stroke);

        // Check for a zig-zag scribble-erase gesture over existing strokes
        if !self.strokes.is_empty() && is_scribble_erase(&finished) {
            let erased = self.erase_strokes_intersecting(&finished);
            if erased > 0 {
                self.train_feedback = Some(format!("Erased {} stroke(s) ⌫", erased));
                self.last_stroke_time = None;
                self.recompute_tokens();
                return StrokeFinishOutcome::Erased(erased);
            }
        }

        let tuples: Vec<(f32, f32, f32)> =
            finished.iter().map(|p| (p.x, p.y, p.pressure)).collect();
        self.strokes.push(finished);
        self.redo_stack.clear();
        self.last_stroke_time = Some(Instant::now());
        self.recompute_tokens();
        StrokeFinishOutcome::Committed(tuples)
    }

    /// Erases any committed stroke within normalized radius `radius` of `(nx, ny)` (for barrel eraser).
    pub fn erase_at(&mut self, nx: f32, ny: f32, radius: f32) -> usize {
        let mut removed = Vec::new();
        let mut i = 0;
        while i < self.strokes.len() {
            let hit = self.strokes[i]
                .iter()
                .any(|p| (p.x - nx).hypot(p.y - ny) <= radius);
            if hit {
                removed.push(self.strokes.remove(i));
            } else {
                i += 1;
            }
        }
        let count = removed.len();
        if count > 0 {
            self.redo_stack.extend(removed);
            self.recompute_tokens();
        }
        count
    }

    fn erase_strokes_intersecting(&mut self, scribble: &[InkPoint]) -> usize {
        let Some((s_min_x, s_min_y, s_max_x, s_max_y)) = stroke_bounds(scribble) else {
            return 0;
        };
        let pad = 0.015;
        let (x0, y0, x1, y1) = (s_min_x - pad, s_min_y - pad, s_max_x + pad, s_max_y + pad);

        let mut removed = Vec::new();
        let mut i = 0;
        while i < self.strokes.len() {
            let overlaps = self.strokes[i]
                .iter()
                .any(|p| p.x >= x0 && p.x <= x1 && p.y >= y0 && p.y <= y1);
            if overlaps {
                removed.push(self.strokes.remove(i));
            } else {
                i += 1;
            }
        }
        let count = removed.len();
        self.redo_stack.extend(removed);
        count
    }

    pub fn add_remote_stroke(&mut self, color: [u8; 3], points: &[(f32, f32, f32)]) {
        let stroke: Vec<InkPoint> = points
            .iter()
            .map(|&(x, y, pressure)| InkPoint { x, y, pressure })
            .collect();
        if !stroke.is_empty() {
            self.remote_strokes.push((color, stroke));
        }
    }

    pub fn current_stroke_tuples(&self) -> Vec<(f32, f32, f32)> {
        self.active_stroke
            .iter()
            .map(|p| (p.x, p.y, p.pressure))
            .collect()
    }

    pub fn poll_auto_commit(&mut self) -> Option<String> {
        let delay = self.auto_commit_ms?;
        let last = self.last_stroke_time?;
        if self.active_stroke.is_empty()
            && !self.tokens.is_empty()
            && last.elapsed() >= Duration::from_millis(delay)
        {
            self.last_stroke_time = None;
            return self.commit_all_tokens();
        }
        None
    }

    pub fn clear(&mut self) {
        self.strokes.clear();
        self.redo_stack.clear();
        self.active_stroke.clear();
        self.remote_strokes.clear();
        self.tokens.clear();
        self.selected_token = None;
        self.last_stroke_time = None;
    }

    pub fn undo_stroke(&mut self) -> bool {
        if !self.active_stroke.is_empty() {
            self.active_stroke.clear();
            self.recompute_tokens();
            return true;
        }
        if let Some(last) = self.strokes.pop() {
            self.redo_stack.push(last);
            self.recompute_tokens();
            return true;
        }
        false
    }

    pub fn redo_stroke(&mut self) -> bool {
        if let Some(stroke) = self.redo_stack.pop() {
            self.strokes.push(stroke);
            self.recompute_tokens();
            return true;
        }
        false
    }

    /// Joins all recognized tokens into a single string (inserting spaces between distinct glyphs) and clears unless `diagram_mode`.
    pub fn commit_all_tokens(&mut self) -> Option<String> {
        if self.tokens.is_empty() {
            return None;
        }
        let joined: String = self
            .tokens
            .iter()
            .map(|t| t.chosen.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        if !self.diagram_mode {
            self.clear();
        }
        Some(joined)
    }

    pub fn replace_token_choice(&mut self, token_idx: usize, new_sym: &str) {
        if let Some(tok) = self.tokens.get_mut(token_idx) {
            tok.chosen = new_sym.to_string();
        }
    }

    /// Teaches the recognizer the strokes of `token_idx` (or all strokes if `None`) as `label`.
    pub fn learn_symbol(&mut self, label: &str, token_idx: Option<usize>) -> bool {
        let sym = label.trim();
        if sym.is_empty() || self.strokes.is_empty() {
            return false;
        }

        let target_indices: Vec<usize> = match token_idx.and_then(|i| self.tokens.get(i)) {
            Some(tok) => tok.stroke_indices.clone(),
            None => (0..self.strokes.len()).collect(),
        };

        let raw_pts: Vec<CloudPoint> = target_indices
            .iter()
            .enumerate()
            .filter_map(|(local_sid, &global_sid)| {
                self.strokes.get(global_sid).map(|s| (local_sid, s))
            })
            .flat_map(|(stroke_id, stroke)| {
                stroke.iter().map(move |pt| CloudPoint {
                    x: pt.x,
                    y: pt.y,
                    stroke_id,
                })
            })
            .collect();

        if raw_pts.len() < 2 {
            return false;
        }

        let cloud = normalize_cloud(&raw_pts, CLOUD_SAMPLES);
        let desc = format!("Learned ({})", sym);

        self.templates.push(SymbolTemplate {
            sym: sym.to_string(),
            name: desc.clone(),
            cloud: cloud.clone(),
            user_trained: true,
        });

        self.user_store.templates.push(SavedTemplate {
            sym: sym.to_string(),
            name: desc,
            cloud,
        });
        save_user_templates(&self.user_store);

        self.train_feedback = Some(format!("Learned '{}' ✓", sym));
        self.recompute_tokens();
        true
    }

    pub fn recompute_tokens(&mut self) {
        if self.strokes.is_empty() {
            self.tokens.clear();
            self.selected_token = None;
            return;
        }

        // In single-symbol mode, treat all strokes as one cluster;
        // in continuous mode, segment strokes into horizontal symbol clusters.
        let clusters: Vec<Vec<usize>> = if !self.continuous_mode {
            vec![(0..self.strokes.len()).collect()]
        } else {
            cluster_strokes_horizontally(&self.strokes)
        };

        let prev_choices: Vec<(f32, String)> = self
            .tokens
            .iter()
            .map(|t| (t.x_min, t.chosen.clone()))
            .collect();

        let mut new_tokens = Vec::with_capacity(clusters.len());
        for stroke_indices in clusters {
            let (mut x_min, mut x_max) = (f32::MAX, f32::MIN);
            let mut raw_pts = Vec::new();
            for (local_sid, &global_sid) in stroke_indices.iter().enumerate() {
                if let Some(stroke) = self.strokes.get(global_sid) {
                    for pt in stroke {
                        x_min = x_min.min(pt.x);
                        x_max = x_max.max(pt.x);
                        raw_pts.push(CloudPoint {
                            x: pt.x,
                            y: pt.y,
                            stroke_id: local_sid,
                        });
                    }
                }
            }
            if raw_pts.len() < 2 {
                continue;
            }

            let alternates = self.classify_cloud(&raw_pts);
            let default_sym = alternates
                .first()
                .map(|a| a.0.clone())
                .unwrap_or_else(|| "?".into());

            // Preserve user's manual override if this cluster's left edge matches an earlier token
            let chosen = prev_choices
                .iter()
                .find(|(px, _)| (*px - x_min).abs() < 0.015)
                .map(|(_, sym)| sym.clone())
                .unwrap_or(default_sym);

            new_tokens.push(RecognizedToken {
                stroke_indices,
                x_min,
                x_max,
                chosen,
                alternates,
            });
        }

        self.tokens = new_tokens;
        if let Some(sel) = self.selected_token {
            if sel >= self.tokens.len() {
                self.selected_token = self.tokens.len().checked_sub(1);
            }
        }
    }

    fn classify_cloud(&self, raw_pts: &[CloudPoint]) -> Vec<(String, String, f32)> {
        let query = normalize_cloud(raw_pts, CLOUD_SAMPLES);
        let mut best_by_sym: Vec<(String, String, f32)> = Vec::new();

        for tpl in &self.templates {
            let mut d = greedy_cloud_match(&query, &tpl.cloud);
            if tpl.user_trained {
                d *= 0.86; // Favor user's personal handwriting samples
            }
            if let Some(existing) = best_by_sym.iter_mut().find(|(s, _, _)| s == &tpl.sym) {
                if d < existing.2 {
                    existing.1 = tpl.name.clone();
                    existing.2 = d;
                }
            } else {
                best_by_sym.push((tpl.sym.clone(), tpl.name.clone(), d));
            }
        }

        best_by_sym.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(Ordering::Equal));
        best_by_sym.truncate(4);
        best_by_sym
    }
}

fn stroke_bounds(stroke: &[InkPoint]) -> Option<(f32, f32, f32, f32)> {
    let &first = stroke.first()?;
    Some(stroke.iter().fold(
        (first.x, first.y, first.x, first.y),
        |(min_x, min_y, max_x, max_y), p| {
            (
                min_x.min(p.x),
                min_y.min(p.y),
                max_x.max(p.x),
                max_y.max(p.y),
            )
        },
    ))
}

/// Detects a back-and-forth scribble gesture (3+ direction reversals with dense ink).
fn is_scribble_erase(stroke: &[InkPoint]) -> bool {
    if stroke.len() < 10 {
        return false;
    }
    let Some((min_x, min_y, max_x, max_y)) = stroke_bounds(stroke) else {
        return false;
    };
    let w = max_x - min_x;
    let h = max_y - min_y;
    let diag = w.hypot(h);
    if diag < 0.04 {
        return false;
    }

    let path_len: f32 = stroke
        .windows(2)
        .map(|w| (w[0].x - w[1].x).hypot(w[0].y - w[1].y))
        .sum();
    if path_len < diag * 2.6 {
        return false;
    }

    let count_reversals = |extract: fn(&InkPoint) -> f32| -> usize {
        let mut last_dir = 0i8;
        let mut reversals = 0usize;
        for win in stroke.windows(2) {
            let delta = extract(&win[1]) - extract(&win[0]);
            if delta.abs() < 0.008 {
                continue;
            }
            let dir = if delta > 0.0 { 1 } else { -1 };
            if last_dir != 0 && dir != last_dir {
                reversals += 1;
            }
            last_dir = dir;
        }
        reversals
    };

    let x_rev = count_reversals(|p| p.x);
    let y_rev = count_reversals(|p| p.y);
    x_rev >= 3 || y_rev >= 3
}

/// Groups strokes into left-to-right symbol clusters when their X-intervals overlap or nearly touch.
fn cluster_strokes_horizontally(strokes: &[Vec<InkPoint>]) -> Vec<Vec<usize>> {
    let mut spans: Vec<(usize, f32, f32)> = strokes
        .iter()
        .enumerate()
        .filter_map(|(idx, s)| {
            let (mut min_x, mut max_x) = (f32::MAX, f32::MIN);
            for pt in s {
                min_x = min_x.min(pt.x);
                max_x = max_x.max(pt.x);
            }
            (min_x <= max_x).then_some((idx, min_x, max_x))
        })
        .collect();

    spans.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(Ordering::Equal));

    let mut clusters: Vec<(Vec<usize>, f32, f32)> = Vec::new();
    let merge_gap = 0.022;

    for (idx, s_min, s_max) in spans {
        if let Some(last) = clusters.last_mut() {
            let overlap = (last.2.min(s_max) - last.1.max(s_min)).max(0.0);
            let min_width = (last.2 - last.1).min(s_max - s_min).max(0.01);
            if s_min <= last.2 + merge_gap && (overlap / min_width >= 0.25 || s_min <= last.2) {
                last.0.push(idx);
                last.1 = last.1.min(s_min);
                last.2 = last.2.max(s_max);
                continue;
            }
        }
        clusters.push((vec![idx], s_min, s_max));
    }

    clusters.into_iter().map(|(idxs, _, _)| idxs).collect()
}

fn user_templates_path() -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        Path::new(&home).join(".config/agda-hott-studio/pen-templates.toml")
    } else {
        PathBuf::from("pen-templates.toml")
    }
}

fn load_user_templates() -> TemplateStore {
    let path = user_templates_path();
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| toml::from_str::<TemplateStore>(&raw).ok())
        .unwrap_or_default()
}

fn save_user_templates(store: &TemplateStore) {
    let path = user_templates_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(serialized) = toml::to_string_pretty(store) {
        let _ = fs::write(path, serialized);
    }
}

// --- $P Point-Cloud Math ---

fn normalize_cloud(points: &[CloudPoint], n: usize) -> Vec<CloudPoint> {
    let mut resampled = resample_points(points, n);
    if resampled.is_empty() {
        return resampled;
    }

    let (min_x, min_y, max_x, max_y) = resampled.iter().fold(
        (f32::MAX, f32::MAX, f32::MIN, f32::MIN),
        |(min_x, min_y, max_x, max_y), p| {
            (
                min_x.min(p.x),
                min_y.min(p.y),
                max_x.max(p.x),
                max_y.max(p.y),
            )
        },
    );

    let scale = (max_x - min_x).max(max_y - min_y).max(1e-4);
    for p in &mut resampled {
        p.x = (p.x - min_x) / scale;
        p.y = (p.y - min_y) / scale;
    }

    let len = resampled.len() as f32;
    let (sum_x, sum_y) = resampled
        .iter()
        .fold((0.0, 0.0), |(sx, sy), p| (sx + p.x, sy + p.y));
    let (cx, cy) = (sum_x / len, sum_y / len);

    for p in &mut resampled {
        p.x -= cx;
        p.y -= cy;
    }
    resampled
}

fn resample_points(points: &[CloudPoint], n: usize) -> Vec<CloudPoint> {
    let Some(&first) = points.first() else {
        return Vec::new();
    };

    let total_len: f32 = points
        .windows(2)
        .filter(|w| w[0].stroke_id == w[1].stroke_id)
        .map(|w| w[0].dist(w[1]))
        .sum();

    if total_len < 1e-4 || n <= 1 {
        return vec![first; n];
    }

    let interval = total_len / (n - 1) as f32;
    let mut dist_acc = 0.0f32;
    let mut out = Vec::with_capacity(n);
    out.push(first);

    let mut queue: VecDeque<CloudPoint> = points.iter().copied().collect();
    let Some(mut prev) = queue.pop_front() else {
        return out;
    };

    while let Some(curr) = queue.front().copied() {
        if curr.stroke_id != prev.stroke_id {
            prev = queue.pop_front().unwrap();
            continue;
        }
        let d = prev.dist(curr);
        if dist_acc + d >= interval && d > 1e-6 {
            let t = (interval - dist_acc) / d;
            let q = CloudPoint {
                x: prev.x + t * (curr.x - prev.x),
                y: prev.y + t * (curr.y - prev.y),
                stroke_id: curr.stroke_id,
            };
            out.push(q);
            prev = q;
            dist_acc = 0.0;
        } else {
            dist_acc += d;
            prev = queue.pop_front().unwrap();
        }
    }

    if let Some(&last) = out.last() {
        out.resize(n, last);
    }
    out
}

fn greedy_cloud_match(a: &[CloudPoint], b: &[CloudPoint]) -> f32 {
    let n = a.len().min(b.len());
    if n == 0 {
        return f32::MAX;
    }
    let step = (n as f32).sqrt().floor().max(1.0) as usize;

    (0..n)
        .step_by(step)
        .flat_map(|start| [cloud_distance(a, b, start), cloud_distance(b, a, start)])
        .fold(f32::MAX, f32::min)
}

fn cloud_distance(a: &[CloudPoint], b: &[CloudPoint], start: usize) -> f32 {
    let n = a.len().min(b.len());
    let mut matched = vec![false; n];
    let mut sum = 0.0f32;

    for offset in 0..n {
        let i = (start + offset) % n;
        let pt_a = a[i];

        if let Some((best_j, best_d)) = b
            .iter()
            .take(n)
            .enumerate()
            .filter(|(j, _)| !matched[*j])
            .map(|(j, &pt_b)| (j, pt_a.dist(pt_b)))
            .min_by(|x, y| x.1.partial_cmp(&y.1).unwrap_or(Ordering::Equal))
        {
            matched[best_j] = true;
            let weight = 1.0 - (offset as f32 / n as f32);
            sum += weight * best_d;
        }
    }
    sum
}

fn tpl(sym: &str, name: &str, strokes: &[&[(f32, f32)]]) -> SymbolTemplate {
    let pts: Vec<CloudPoint> = strokes
        .iter()
        .enumerate()
        .flat_map(|(stroke_id, stroke)| {
            stroke
                .iter()
                .map(move |&(x, y)| CloudPoint { x, y, stroke_id })
        })
        .collect();

    SymbolTemplate {
        sym: sym.into(),
        name: name.into(),
        cloud: normalize_cloud(&pts, CLOUD_SAMPLES),
        user_trained: false,
    }
}

fn build_hott_templates() -> Vec<SymbolTemplate> {
    vec![
        tpl("→", "Arrow (\\to)", &[&[(0.0, 0.5), (1.0, 0.5)], &[(0.7, 0.25), (1.0, 0.5), (0.7, 0.75)]]),
        tpl("←", "Left arrow (\\<-)", &[&[(1.0, 0.5), (0.0, 0.5)], &[(0.3, 0.25), (0.0, 0.5), (0.3, 0.75)]]),
        tpl("≡", "Path equality (\\==)", &[&[(0.1, 0.25), (0.9, 0.25)], &[(0.1, 0.5), (0.9, 0.5)], &[(0.1, 0.75), (0.9, 0.75)]]),
        tpl("∼", "Homotopy (\\~)", &[&[(0.1, 0.55), (0.35, 0.35), (0.65, 0.65), (0.9, 0.45)]]),
        tpl("≃", "Equivalence (\\simeq)", &[&[(0.1, 0.4), (0.35, 0.22), (0.65, 0.55), (0.9, 0.38)], &[(0.1, 0.72), (0.9, 0.72)]]),
        tpl("λ", "Lambda (\\lambda)", &[&[(0.2, 0.1), (0.8, 0.9)], &[(0.52, 0.52), (0.2, 0.9)]]),
        tpl("∀", "Forall (\\forall)", &[&[(0.15, 0.1), (0.5, 0.9), (0.85, 0.1)], &[(0.25, 0.5), (0.75, 0.5)]]),
        tpl("∃", "Exists (\\exists)", &[&[(0.2, 0.15), (0.8, 0.15), (0.8, 0.85), (0.2, 0.85)], &[(0.25, 0.5), (0.8, 0.5)]]),
        tpl("Σ", "Sigma (\\Sigma)", &[&[(0.85, 0.1), (0.15, 0.1), (0.55, 0.5), (0.15, 0.9), (0.85, 0.9)]]),
        tpl("Π", "Pi (\\Pi)", &[&[(0.15, 0.15), (0.85, 0.15)], &[(0.3, 0.15), (0.3, 0.9)], &[(0.7, 0.15), (0.7, 0.9)]]),
        tpl("♭", "Flat modality (\\flat)", &[&[(0.3, 0.1), (0.3, 0.9), (0.68, 0.72), (0.65, 0.48), (0.3, 0.58)]]),
        tpl("♯", "Sharp modality (\\sharp)", &[&[(0.35, 0.1), (0.35, 0.9)], &[(0.65, 0.1), (0.65, 0.9)], &[(0.15, 0.38), (0.85, 0.32)], &[(0.15, 0.68), (0.85, 0.62)]]),
        tpl("◯", "Shape modality (\\bigcirc)", &[&[(0.5, 0.1), (0.85, 0.3), (0.9, 0.5), (0.85, 0.7), (0.5, 0.9), (0.15, 0.7), (0.1, 0.5), (0.15, 0.3), (0.5, 0.1)]]),
        tpl("∂", "Boundary (\\partial)", &[&[(0.25, 0.22), (0.55, 0.12), (0.78, 0.35), (0.78, 0.75), (0.5, 0.9), (0.25, 0.75), (0.3, 0.52), (0.75, 0.52)]]),
        tpl("∇", "Nabla connection (\\nabla)", &[&[(0.15, 0.15), (0.85, 0.15), (0.5, 0.88), (0.15, 0.15)]]),
        tpl("□", "Cubical box (\\sq)", &[&[(0.18, 0.18), (0.82, 0.18), (0.82, 0.82), (0.18, 0.82), (0.18, 0.18)]]),
        tpl("⊗", "Tensor product (\\otimes)", &[&[(0.5, 0.1), (0.88, 0.5), (0.5, 0.9), (0.12, 0.5), (0.5, 0.1)], &[(0.25, 0.25), (0.75, 0.75)], &[(0.75, 0.25), (0.25, 0.75)]]),
        tpl("⊕", "Direct sum (\\oplus)", &[&[(0.5, 0.1), (0.88, 0.5), (0.5, 0.9), (0.12, 0.5), (0.5, 0.1)], &[(0.5, 0.15), (0.5, 0.85)], &[(0.15, 0.5), (0.85, 0.5)]]),
        tpl("×", "Product type (\\times)", &[&[(0.2, 0.2), (0.8, 0.8)], &[(0.8, 0.2), (0.2, 0.8)]]),
        tpl("⊢", "Turnstile boundary (\\|-)", &[&[(0.25, 0.15), (0.25, 0.85)], &[(0.25, 0.5), (0.85, 0.5)]]),
        tpl("∙", "Path concat (\\bullet)", &[&[(0.45, 0.45), (0.55, 0.45), (0.55, 0.55), (0.45, 0.55), (0.45, 0.45)]]),
        tpl("Ω", "Loop space (\\Omega)", &[&[(0.15, 0.85), (0.35, 0.85), (0.22, 0.55), (0.3, 0.22), (0.5, 0.12), (0.7, 0.22), (0.78, 0.55), (0.65, 0.85), (0.85, 0.85)]]),
        // Common HoTT & Cubical variables (i, j, p, q, x, y, A, B) so full expressions work out of the box
        tpl("i", "Interval var i", &[&[(0.5, 0.35), (0.5, 0.85)], &[(0.5, 0.15), (0.52, 0.18)]]),
        tpl("j", "Interval var j", &[&[(0.55, 0.35), (0.55, 0.82), (0.35, 0.9)], &[(0.55, 0.15), (0.57, 0.18)]]),
        tpl("p", "Path var p", &[&[(0.3, 0.25), (0.3, 0.9)], &[(0.3, 0.3), (0.68, 0.35), (0.68, 0.58), (0.3, 0.62)]]),
        tpl("q", "Path var q", &[&[(0.68, 0.3), (0.32, 0.35), (0.32, 0.58), (0.68, 0.62)], &[(0.68, 0.25), (0.68, 0.9)]]),
        tpl("x", "Point var x", &[&[(0.25, 0.3), (0.75, 0.8)], &[(0.75, 0.3), (0.25, 0.8)]]),
        tpl("y", "Point var y", &[&[(0.25, 0.3), (0.5, 0.6)], &[(0.75, 0.3), (0.3, 0.9)]]),
        tpl("A", "Type var A", &[&[(0.2, 0.85), (0.5, 0.15), (0.8, 0.85)], &[(0.32, 0.58), (0.68, 0.58)]]),
        tpl("B", "Type var B", &[&[(0.25, 0.15), (0.25, 0.85)], &[(0.25, 0.15), (0.68, 0.28), (0.25, 0.5), (0.72, 0.68), (0.25, 0.85)]]),
    ]
}
