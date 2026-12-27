const CLOUD_SAMPLES: usize = 32;

#[derive(Clone, Copy)]
struct CloudPoint {
    x: f32,
    y: f32,
    stroke_id: usize,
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
        if self.active_stroke.last().map_or(true, |prev| {
            ((prev.x - pt.x).powi(2) + (prev.y - pt.y).powi(2)).sqrt() >= 0.006
        }) {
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
        let sym = self.candidates.get(idx).map(|c| c.0)?;
        if !self.diagram_mode {
            self.clear();
        }
        Some(sym)
    }

    pub fn recompute_candidates(&mut self) {
        if self.strokes.is_empty() {
            self.candidates.clear();
            return;
        }
        let mut raw_pts = Vec::new();
        for (sid, stroke) in self.strokes.iter().enumerate() {
            for pt in stroke {
                raw_pts.push(CloudPoint {
                    x: pt.x,
                    y: pt.y,
                    stroke_id: sid,
                });
            }
        }
        if raw_pts.len() < 2 {
            return;
        }
        let query = normalize_cloud(&raw_pts, CLOUD_SAMPLES);
        let mut scored: Vec<(&'static str, &'static str, f32)> = self
            .templates
            .iter()
            .map(|tpl| {
                let d = greedy_cloud_match(&query, &tpl.cloud);
                (tpl.sym, tpl.name, d)
            })
            .collect();
        scored.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
        scored.truncate(4);
        self.candidates = scored;
    }
}

fn normalize_cloud(points: &[CloudPoint], n: usize) -> Vec<CloudPoint> {
    let mut resampled = resample_points(points, n);
    let (mut min_x, mut min_y) = (f32::MAX, f32::MAX);
    let (mut max_x, mut max_y) = (f32::MIN, f32::MIN);
    for p in &resampled {
        min_x = min_x.min(p.x);
        min_y = min_y.min(p.y);
        max_x = max_x.max(p.x);
        max_y = max_y.max(p.y);
    }
    let scale = (max_x - min_x).max(max_y - min_y).max(1e-4);
    for p in &mut resampled {
        p.x = (p.x - min_x) / scale;
        p.y = (p.y - min_y) / scale;
    }

    let (mut cx, mut cy) = (0.0, 0.0);
    for p in &resampled {
        cx += p.x;
        cy += p.y;
    }
    cx /= resampled.len() as f32;
    cy /= resampled.len() as f32;
    for p in &mut resampled {
        p.x -= cx;
        p.y -= cy;
    }
    resampled
}

fn resample_points(points: &[CloudPoint], n: usize) -> Vec<CloudPoint> {
    let mut total_len = 0.0f32;
    for i in 1..points.len() {
        if points[i].stroke_id == points[i - 1].stroke_id {
            total_len += ((points[i].x - points[i - 1].x).powi(2)
                + (points[i].y - points[i - 1].y).powi(2))
            .sqrt();
        }
    }
    if total_len < 1e-4 {
        return vec![points[0]; n];
    }

    let interval = total_len / (n - 1) as f32;
    let mut dist_acc = 0.0f32;
    let mut out = Vec::with_capacity(n);
    out.push(points[0]);

    let mut pts: Vec<CloudPoint> = points.to_vec();
    let mut i = 1usize;
    while i < pts.len() {
        if pts[i].stroke_id != pts[i - 1].stroke_id {
            i += 1;
            continue;
        }
        let dx = pts[i].x - pts[i - 1].x;
        let dy = pts[i].y - pts[i - 1].y;
        let d = (dx * dx + dy * dy).sqrt();
        if dist_acc + d >= interval && d > 1e-6 {
            let t = (interval - dist_acc) / d;
            let q = CloudPoint {
                x: pts[i - 1].x + t * dx,
                y: pts[i - 1].y + t * dy,
                stroke_id: pts[i].stroke_id,
            };
            out.push(q);
            pts.insert(i, q);
            dist_acc = 0.0;
        } else {
            dist_acc += d;
        }
        i += 1;
    }
    while out.len() < n {
        out.push(*out.last().unwrap());
    }
    out.truncate(n);
    out
}

fn greedy_cloud_match(a: &[CloudPoint], b: &[CloudPoint]) -> f32 {
    let step = (a.len() as f32).powf(0.5).floor().max(1.0) as usize;
    let mut min_dist = f32::MAX;
    let mut i = 0;
    while i < a.len() {
        min_dist = min_dist.min(cloud_distance(a, b, i));
        min_dist = min_dist.min(cloud_distance(b, a, i));
        i += step;
    }
    min_dist
}

fn cloud_distance(a: &[CloudPoint], b: &[CloudPoint], start: usize) -> f32 {
    let n = a.len();
    let mut matched = vec![false; n];
    let mut sum = 0.0f32;
    let mut i = start;
    loop {
        let mut best_j = 0;
        let mut best_d = f32::MAX;
        for (j, used) in matched.iter().enumerate() {
            if !used {
                let d = ((a[i].x - b[j].x).powi(2) + (a[i].y - b[j].y).powi(2)).sqrt();
                if d < best_d {
                    best_d = d;
                    best_j = j;
                }
            }
        }
        matched[best_j] = true;
        let weight = 1.0 - (((i + n - start) % n) as f32 / n as f32);
        sum += weight * best_d;
        i = (i + 1) % n;
        if i == start {
            break;
        }
    }
    sum
}

fn tpl(sym: &'static str, name: &'static str, strokes: &[&[(f32, f32)]]) -> SymbolTemplate {
    let mut pts = Vec::new();
    for (sid, s) in strokes.iter().enumerate() {
        for &(x, y) in *s {
            pts.push(CloudPoint {
                x,
                y,
                stroke_id: sid,
            });
        }
    }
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
