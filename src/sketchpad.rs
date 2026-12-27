use std::cmp::Ordering;
use std::collections::VecDeque;

const CLOUD_SAMPLES: usize = 32;

#[derive(Clone, Copy)]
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
    /// Normalized coordinates in `0.0..=1.0` across the scratchpad canvas
    pub x: f32,
    pub y: f32,
    pub pressure: f32,
}

struct SymbolTemplate {
    sym: &'static str,
    name: &'static str,
    cloud: Vec<CloudPoint>,
}

pub struct PenSketchpad {
    pub open: bool,
    pub diagram_mode: bool,
    pub strokes: Vec<Vec<InkPoint>>,
    pub active_stroke: Vec<InkPoint>,
    pub last_pressure: f32,
    templates: Vec<SymbolTemplate>,
    pub candidates: Vec<(&'static str, &'static str, f32)>,
}

impl PenSketchpad {
    pub fn new() -> Self {
        Self {
            open: false,
            diagram_mode: false,
            strokes: Vec::new(),
            active_stroke: Vec::new(),
            last_pressure: 0.65,
            templates: build_hott_templates(),
            candidates: Vec::new(),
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
            .is_none_or(|prev| (prev.x - pt.x).hypot(prev.y - pt.y) >= 0.006);

        if far_enough {
            self.active_stroke.push(pt);
        }
    }

    pub fn finish_stroke(&mut self) {
        if !self.active_stroke.is_empty() {
            let finished = std::mem::take(&mut self.active_stroke);
            self.strokes.push(finished);
            self.recompute_candidates();
        }
    }

    pub fn clear(&mut self) {
        self.strokes.clear();
        self.active_stroke.clear();
        self.candidates.clear();
    }

    pub fn undo_stroke(&mut self) {
        if !self.active_stroke.is_empty() {
            self.active_stroke.clear();
        } else {
            self.strokes.pop();
        }
        self.recompute_candidates();
    }

    pub fn pick_candidate(&mut self, idx: usize) -> Option<&'static str> {
        let &(sym, _, _) = self.candidates.get(idx)?;
        if !self.diagram_mode {
            self.clear();
        }
        Some(sym)
    }

    pub fn recompute_candidates(&mut self) {
        let raw_pts: Vec<CloudPoint> = self
            .strokes
            .iter()
            .enumerate()
            .flat_map(|(stroke_id, stroke)| {
                stroke.iter().map(move |pt| CloudPoint {
                    x: pt.x,
                    y: pt.y,
                    stroke_id,
                })
            })
            .collect();

        if raw_pts.len() < 2 {
            self.candidates.clear();
            return;
        }

        let query = normalize_cloud(&raw_pts, CLOUD_SAMPLES);
        let mut scored: Vec<(&'static str, &'static str, f32)> = self
            .templates
            .iter()
            .map(|tpl| (tpl.sym, tpl.name, greedy_cloud_match(&query, &tpl.cloud)))
            .collect();

        scored.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(Ordering::Equal));
        scored.truncate(4);
        self.candidates = scored;
    }
}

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

fn tpl(sym: &'static str, name: &'static str, strokes: &[&[(f32, f32)]]) -> SymbolTemplate {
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
        sym,
        name,
        cloud: normalize_cloud(&pts, CLOUD_SAMPLES),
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
    ]
}
