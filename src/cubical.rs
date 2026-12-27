#[derive(Debug, Clone, Default)]
pub struct CubicalSquare {
    pub axis_x: String,
    pub axis_y: String,
    pub left: Option<String>,   // axis_x = i0
    pub right: Option<String>,  // axis_x = i1
    pub bottom: Option<String>, // axis_y = i0
    pub top: Option<String>,    // axis_y = i1
    pub extra: Vec<String>,
}

impl CubicalSquare {
    /// Parses Agda boundary strings into a 2D square when at least 3 faces are present.
    pub fn from_boundaries(boundaries: &[String]) -> Option<Self> {
        if boundaries.len() < 3 {
            return None;
        }

        let mut parsed: Vec<(String, String, String)> = Vec::new();
        let mut extra = Vec::new();

        for b in boundaries {
            let trimmed = b.trim().trim_start_matches('⊢').trim();
            if let Some((lhs, rhs)) = trimmed
                .split_once('⊢')
                .or_else(|| trimmed.split_once("→"))
                .or_else(|| trimmed.split_once("->"))
                .or_else(|| trimmed.split_once('↦'))
            {
                let lhs = lhs.trim();
                let rhs = rhs.trim().to_string();
                if let Some((var, endpt)) = lhs.split_once('=') {
                    let var = var.trim().to_string();
                    let endpt = endpt.trim().to_string();
                    if !var.contains(' ') && (endpt == "i0" || endpt == "i1") {
                        parsed.push((var, endpt, rhs));
                        continue;
                    }
                }
            }
            extra.push(trimmed.to_string());
        }

        let mut axes: Vec<String> = Vec::new();
        for (var, _, _) in &parsed {
            if !axes.contains(var) {
                axes.push(var.clone());
            }
        }

        if axes.len() < 2 {
            return None;
        }

        axes.sort();
        let axis_x = axes[0].clone();
        let axis_y = axes[1].clone();
        let mut sq = Self {
            axis_x: axis_x.clone(),
            axis_y: axis_y.clone(),
            extra,
            ..Default::default()
        };

        for (var, endpt, expr) in parsed {
            if var == axis_x {
                if endpt == "i0" {
                    sq.left = Some(expr);
                } else {
                    sq.right = Some(expr);
                }
            } else if var == axis_y {
                if endpt == "i0" {
                    sq.bottom = Some(expr);
                } else {
                    sq.top = Some(expr);
                }
            } else {
                sq.extra.push(format!("{} = {} → {}", var, endpt, expr));
            }
        }

        Some(sq)
    }

    /// Renders an ASCII 2D square / open-lid diagram for the TUI Goal & Boundaries pane.
    pub fn render_ascii(&self, goal_id: Option<usize>) -> String {
        let top_lbl = self
            .top
            .as_deref()
            .map(|e| format!("{} = i1 ↦ {}", self.axis_y, e))
            .unwrap_or_else(|| format!("{} = i1 ↦ [OPEN LID]", self.axis_y));

        let bot_lbl = self
            .bottom
            .as_deref()
            .map(|e| format!("{} = i0 ↦ {}", self.axis_y, e))
            .unwrap_or_else(|| format!("{} = i0 ↦ [OPEN LID]", self.axis_y));

        let left_lbl = self
            .left
            .as_deref()
            .map(|e| format!("{} = i0 ↦ {}", self.axis_x, e))
            .unwrap_or_else(|| format!("{} = i0 ↦ [OPEN]", self.axis_x));

        let right_lbl = self
            .right
            .as_deref()
            .map(|e| format!("{} = i1 ↦ {}", self.axis_x, e))
            .unwrap_or_else(|| format!("{} = i1 ↦ [OPEN]", self.axis_x));

        let center_tag = match goal_id {
            Some(id) => format!("?{}({},{})", id, self.axis_x, self.axis_y),
            None => format!("filler({},{})", self.axis_x, self.axis_y),
        };

        let top_bar = if self.top.is_some() {
            "●───────────────────●"
        } else {
            "●┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄●"
        };
        let bot_bar = if self.bottom.is_some() {
            "●───────────────────●"
        } else {
            "●┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄●"
        };
        let l_edge = if self.left.is_some() { '│' } else { '┆' };
        let r_edge = if self.right.is_some() { '│' } else { '┆' };

        let pad = " ".repeat(left_lbl.chars().count() + 1);
        let mut out = String::new();
        out.push_str(&format!("{}    {}\n", pad, top_lbl));
        out.push_str(&format!("{}  {}\n", pad, top_bar));
        out.push_str(&format!(
            "{}  {}                   {}\n",
            pad, l_edge, r_edge
        ));
        out.push_str(&format!(
            "{} {} {:^17} {} {}\n",
            left_lbl, l_edge, center_tag, r_edge, right_lbl
        ));
        out.push_str(&format!(
            "{}  {}                   {}\n",
            pad, l_edge, r_edge
        ));
        out.push_str(&format!("{}  {}\n", pad, bot_bar));
        out.push_str(&format!("{}    {}\n", pad, bot_lbl));
        out.push_str(&format!(
            "  Axes: {} : I (left→right), {} : I (bottom→top)\n",
            self.axis_x, self.axis_y
        ));

        for ex in &self.extra {
            out.push_str(&format!("  ⊢ {}\n", ex));
        }
        out
    }
}
