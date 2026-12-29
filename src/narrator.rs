use crate::cubical::CubicalSquare;
use tts::Tts;

pub struct MathNarrator {
    pub auto_narrate: bool,
    pub last_spoken: String,
    engine: Option<Tts>,
}

impl MathNarrator {
    pub fn new() -> Self {
        Self {
            auto_narrate: false,
            last_spoken: String::new(),
            engine: Tts::default().ok(),
        }
    }

    /// Interrupts any active speech immediately.
    pub fn stop(&mut self) {
        if let Some(ref mut tts) = self.engine {
            let _ = tts.stop();
        }
    }

    /// Returns `true` if the native TTS engine started speaking.
    pub fn speak(&mut self, text: &str) -> bool {
        let clean = text.trim();
        if clean.is_empty() {
            return false;
        }
        self.last_spoken = clean.to_string();

        if let Some(ref mut tts) = self.engine {
            let _ = tts.stop();
            return tts.speak(clean, true).is_ok();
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
            Some(e) => walls.push(format!(
                "top wall at {} equals 1 is {}",
                sq.axis_y,
                verbalize_math_expr(e)
            )),
            None => walls.push(format!("top lid at {} equals 1 is open", sq.axis_y)),
        }
        match &sq.bottom {
            Some(e) => walls.push(format!(
                "bottom wall at {} equals 0 is {}",
                sq.axis_y,
                verbalize_math_expr(e)
            )),
            None => walls.push(format!("bottom lid at {} equals 0 is open", sq.axis_y)),
        }
        match &sq.left {
            Some(e) => walls.push(format!(
                "left wall at {} equals 0 is {}",
                sq.axis_x,
                verbalize_math_expr(e)
            )),
            None => walls.push(format!("left lid at {} equals 0 is open", sq.axis_x)),
        }
        match &sq.right {
            Some(e) => walls.push(format!(
                "right wall at {} equals 1 is {}",
                sq.axis_x,
                verbalize_math_expr(e)
            )),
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

/// Translates HoTT, Greek, and Cubical Agda notation into natural mathematical phrasing.
pub fn verbalize_math_expr(expr: &str) -> String {
    let stripped = expr
        .replace("Agda.Primitive.", "")
        .replace("Cubical.Foundations.Prelude.", "")
        .replace("Cubical.Core.Everything.", "");

    let replacements = [
        // Cubical & HoTT Combinators
        ("PathP", " dependent path "),
        ("hcomp", " homogeneous composition "),
        ("comp", " composition "),
        ("transp", " transport "),
        ("refl", " reflexivity "),
        ("isContr", " is contractible "),
        ("isProp", " is a proposition "),
        ("isSet", " is a set "),
        // Quantifiers, Binders & Arrows
        ("∀", " for all "),
        ("∃", " there exists "),
        ("Σ", " dependent sum "),
        ("Π", " dependent product "),
        ("λ", " lambda "),
        ("→", " to "),
        ("->", " to "),
        ("←", " from "),
        ("<-", " from "),
        ("⇒", " implies "),
        ("⇔", " if and only if "),
        ("↦", " maps to "),
        // Equality, Homotopy & Modalities
        ("≡", " is path equal to "),
        ("∼", " is homotopic to "),
        ("≃", " is equivalent to "),
        ("≅", " is isomorphic to "),
        ("≠", " is not equal to "),
        ("∙", " composed with "),
        ("∘", " composed with "),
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
        ("∈", " in "),
        ("⊆", " subset of "),
        ("†", " dagger "),
        ("ℏ", " h bar "),
        ("ℓ", " ell "),
        // Greek Letters (prevents OS TTS from saying "Greek small letter ...")
        ("α", " alpha "),
        ("β", " beta "),
        ("γ", " gamma "),
        ("Γ", " capital gamma "),
        ("δ", " delta "),
        ("Δ", " capital delta "),
        ("ε", " epsilon "),
        ("ζ", " zeta "),
        ("η", " eta "),
        ("θ", " theta "),
        ("Θ", " capital theta "),
        ("ι", " iota "),
        ("κ", " kappa "),
        ("μ", " mu "),
        ("ν", " nu "),
        ("ξ", " xi "),
        ("π", " pi "),
        ("ρ", " rho "),
        ("σ", " sigma "),
        ("τ", " tau "),
        ("υ", " upsilon "),
        ("φ", " phi "),
        ("Φ", " capital phi "),
        ("χ", " chi "),
        ("ψ", " psi "),
        ("Ψ", " capital psi "),
        ("ω", " omega "),
        ("Ω", " capital omega "),
        // Interval Endpoints, Subscripts & Superscripts
        ("i0", " zero "),
        ("i1", " one "),
        ("₀", " sub 0 "),
        ("₁", " sub 1 "),
        ("₂", " sub 2 "),
        ("₃", " sub 3 "),
        ("₄", " sub 4 "),
        ("₅", " sub 5 "),
        ("ᵢ", " sub i "),
        ("ⱼ", " sub j "),
        ("ₙ", " sub n "),
        ("⁻¹", " inverse "),
        ("²", " squared "),
        ("³", " cubed "),
        // Punctuation & Grouping -> Natural Speech Pauses
        (":", " of type "),
        ("=", " equals "),
        (";", ", "),
        ("(", " "),
        (")", " "),
        ("{", " "),
        ("}", " "),
        ("[", " "),
        ("]", " "),
    ];

    let mut out = stripped;
    for (pat, spoken) in replacements {
        out = out.replace(pat, spoken);
    }

    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
