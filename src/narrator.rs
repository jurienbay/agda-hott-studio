use crate::cubical::CubicalSquare;
use std::process::{Child, Command, Stdio};

pub struct MathNarrator {
    pub auto_narrate: bool,
    pub last_spoken: String,
    active_child: Option<Child>,
}

impl MathNarrator {
    pub fn new() -> Self {
        Self {
            auto_narrate: false,
            last_spoken: String::new(),
            active_child: None,
        }
    }

    /// Stops any currently speaking OS TTS process cleanly.
    pub fn stop(&mut self) {
        if let Some(mut child) = self.active_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// Speaks `text` asynchronously using native macOS (`say`) or Linux (`spd-say` / `espeak-ng`) TTS.
    /// Returns `true` if a speech backend was launched.
    pub fn speak(&mut self, text: &str) -> bool {
        let clean = text.trim();
        if clean.is_empty() {
            return false;
        }
        self.stop();
        self.last_spoken = clean.to_string();

        #[cfg(target_os = "macos")]
        {
            if let Ok(child) = Command::new("say")
                .arg(clean)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                self.active_child = Some(child);
                return true;
            }
        }

        #[cfg(not(target_os = "macos"))]
        {
            for (bin, flag) in [("spd-say", "-e"), ("espeak-ng", "--stdin"), ("espeak", "--stdin")] {
                if flag == "-e" {
                    if let Ok(child) = Command::new(bin)
                        .arg(clean)
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .spawn()
                    {
                        self.active_child = Some(child);
                        return true;
                    }
                } else if let Ok(mut child) = Command::new(bin)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                {
                    if let Some(mut stdin) = child.stdin.take() {
                        use std::io::Write;
                        let _ = stdin.write_all(clean.as_bytes());
                    }
                    self.active_child = Some(child);
                    return true;
                }
            }
        }

        false
    }
}

impl Drop for MathNarrator {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Converts a Cubical Agda goal type, optional 2D boundary square, and context into spoken English.
pub fn verbalize_goal(
    goal_id: Option<usize>,
    goal_type: &str,
    square: Option<&CubicalSquare>,
    context: &[String],
) -> String {
    let mut parts = Vec::new();

    match goal_id {
        Some(id) => parts.push(format!("Goal {}.", id)),
        None => parts.push("Goal.".into()),
    }

    parts.push(format!("Prove: {}.", verbalize_math_expr(goal_type)));

    if let Some(sq) = square {
        let mut walls = Vec::new();
        match &sq.top {
            Some(e) => walls.push(format!("top wall at {} equals 1 is {}", sq.axis_y, verbalize_math_expr(e))),
            None => walls.push(format!("top lid at {} equals 1 is open", sq.axis_y)),
        }
        match &sq.bottom {
            Some(e) => walls.push(format!("bottom wall at {} equals 0 is {}", sq.axis_y, verbalize_math_expr(e))),
            None => walls.push(format!("bottom lid at {} equals 0 is open", sq.axis_y)),
        }
        match &sq.left {
            Some(e) => walls.push(format!("left wall at {} equals 0 is {}", sq.axis_x, verbalize_math_expr(e))),
            None => walls.push(format!("left lid at {} equals 0 is open", sq.axis_x)),
        }
        match &sq.right {
            Some(e) => walls.push(format!("right wall at {} equals 1 is {}", sq.axis_x, verbalize_math_expr(e))),
            None => walls.push(format!("right lid at {} equals 1 is open", sq.axis_x)),
        }
        parts.push(format!("Cubical square boundaries: {}.", walls.join("; ")));
    }

    let visible_ctx: Vec<String> = context
        .iter()
        .filter(|line| !line.contains("not in scope"))
        .take(4)
        .map(|line| verbalize_math_expr(line))
        .collect();

    if !visible_ctx.is_empty() {
        parts.push(format!("In context: {}.", visible_ctx.join("; ")));
    }

    parts.join(" ")
}

/// Summarizes an Agda compiler error for speech synthesis.
pub fn verbalize_error(raw_err: &str) -> String {
    let summary_lines: Vec<String> = raw_err
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("when checking"))
        .take(3)
        .map(verbalize_math_expr)
        .collect();

    if summary_lines.is_empty() {
        "Agda reported a type error.".into()
    } else {
        format!("Agda error: {}.", summary_lines.join(". "))
    }
}

/// Translates HoTT and Cubical Agda notation into natural mathematical phrasing.
pub fn verbalize_math_expr(expr: &str) -> String {
    let stripped = expr
        .replace("Agda.Primitive.", "")
        .replace("Cubical.Foundations.Prelude.", "")
        .replace("Cubical.Core.Everything.", "");

    let replacements = [
        ("PathP", " dependent path "),
        ("hcomp", " homogeneous composition "),
        ("comp", " composition "),
        ("transp", " transport "),
        ("refl", " reflexivity "),
        ("isContr", " is contractible "),
        ("isProp", " is a proposition "),
        ("isSet", " is a set "),
        ("∀", " for all "),
        ("∃", " there exists "),
        ("Σ", " dependent sum "),
        ("Π", " dependent product "),
        ("λ", " lambda "),
        ("→", " to "),
        ("->", " to "),
        ("⇒", " implies "),
        ("⇔", " if and only if "),
        ("↦", " maps to "),
        ("≡", " is path equal to "),
        ("∼", " is homotopic to "),
        ("≃", " is equivalent to "),
        ("≅", " is isomorphic to "),
        ("≠", " is not equal to "),
        ("∙", " composed with "),
        ("♭", " flat "),
        ("♯", " sharp "),
        ("◯", " shape of "),
        ("∂", " boundary of "),
        ("∇", " covariant derivative "),
        ("⊗", " tensor "),
        ("⊕", " direct sum "),
        ("×", " times "),
        ("⊎", " coproduct "),
        ("⊤", " unit type "),
        ("⊥", " empty type "),
        ("∧", " meet "),
        ("∨", " join "),
        ("¬", " not "),
        ("i0", " zero "),
        ("i1", " one "),
        ("₀", " sub 0 "),
        ("₁", " sub 1 "),
        ("₂", " sub 2 "),
        ("₃", " sub 3 "),
        ("⁻¹", " inverse "),
        (":", " of type "),
    ];

    let mut out = stripped;
    for (pat, spoken) in replacements {
        out = out.replace(pat, spoken);
    }

    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
