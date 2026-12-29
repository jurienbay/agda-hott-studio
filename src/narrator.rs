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

    parts.push(format!("Prove {}.", verbalize_structural_type(goal_type)));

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
        parts.push(format!("Cubical boundaries: {}.", walls.join("; ")));
    }

    let visible_ctx: Vec<String> = context
        .iter()
        .filter(|line| !line.contains("not in scope"))
        .take(4)
        .map(|line| verbalize_context_entry(line))
        .collect();

    if !visible_ctx.is_empty() {
        parts.push(format!("Context: {}.", visible_ctx.join("; ")));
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
        .map(verbalize_structural_type)
        .collect();

    if summary_lines.is_empty() {
        "Agda reported a type error.".into()
    } else {
        format!("Agda error: {}.", summary_lines.join(". "))
    }
}

fn verbalize_context_entry(line: &str) -> String {
    if let Some((lhs, rhs)) = split_top_level_op(line, ":") {
        format!(
            "{} of type {}",
            verbalize_math_expr(lhs),
            verbalize_structural_type(rhs)
        )
    } else {
        verbalize_math_expr(line)
    }
}

/// Parses top-level HoTT & Cubical type formers into natural mathematical English.
pub fn verbalize_structural_type(raw: &str) -> String {
    let clean = strip_module_prefixes(raw);
    let trimmed = strip_outer_parens(clean.trim());

    // 1. Dependent function arrow `(x : A) → B` or `∀ x → B` or `A → B`
    if let Some((domain, codomain)) = split_top_level_arrow(trimmed) {
        let dom_clean = strip_outer_parens(domain.trim());
        if let Some((binder, ty)) = split_top_level_op(dom_clean, ":") {
            return format!(
                "given {} of type {}, {}",
                verbalize_math_expr(binder),
                verbalize_structural_type(ty),
                verbalize_structural_type(codomain)
            );
        }
        return format!(
            "from {} to {}",
            verbalize_structural_type(domain),
            verbalize_structural_type(codomain)
        );
    }

    // 2. Dependent sum `Σ[ x ∈ A ] B`
    if let Some(rest) = trimmed.strip_prefix("Σ[") {
        if let Some(close_idx) = rest.find(']') {
            let inside = rest[..close_idx].trim();
            let body = rest[close_idx + 1..].trim();
            if let Some((var, ty)) = split_top_level_op(inside, "∈").or_else(|| split_top_level_op(inside, ":")) {
                return format!(
                    "a pair of {} in {} such that {}",
                    verbalize_math_expr(var),
                    verbalize_structural_type(ty),
                    verbalize_structural_type(body)
                );
            }
        }
    }

    // 3. Path equality `lhs ≡ rhs`
    if let Some((lhs, rhs)) = split_top_level_op(trimmed, "≡") {
        return format!(
            "an identification between {} and {}",
            verbalize_math_expr(lhs),
            verbalize_math_expr(rhs)
        );
    }

    // 4. Equivalence `A ≃ B`
    if let Some((lhs, rhs)) = split_top_level_op(trimmed, "≃") {
        return format!(
            "an equivalence between {} and {}",
            verbalize_structural_type(lhs),
            verbalize_structural_type(rhs)
        );
    }

    // 5. Dependent path `PathP family lhs rhs`
    let args = split_top_level_app(trimmed);
    if args.len() == 4 && args[0] == "PathP" {
        let family = strip_outer_parens(args[1]);
        let family_spoken = if let Some(lam_body) = strip_lambda_prefix(family) {
            verbalize_structural_type(lam_body)
        } else {
            verbalize_structural_type(family)
        };
        return format!(
            "a dependent path in {} from {} to {}",
            family_spoken,
            verbalize_math_expr(args[2]),
            verbalize_math_expr(args[3])
        );
    }

    // 6. Non-dependent `Path A lhs rhs`
    if args.len() == 4 && args[0] == "Path" {
        return format!(
            "a path in {} from {} to {}",
            verbalize_structural_type(args[1]),
            verbalize_math_expr(args[2]),
            verbalize_math_expr(args[3])
        );
    }

    verbalize_math_expr(trimmed)
}

/// Translates HoTT expressions and splits camelCase / kebab-case lemma identifiers.
pub fn verbalize_math_expr(expr: &str) -> String {
    let stripped = strip_module_prefixes(expr);

    // Split camelCase / kebab-case identifiers before symbol expansion
    let mut tokenized = String::with_capacity(stripped.len() * 2);
    let mut word_buf = String::new();

    for ch in stripped.chars() {
        if ch.is_alphanumeric() || ch == '-' || ch == '_' || ch == '\'' || ch == '⁻' {
            word_buf.push(ch);
        } else {
            if !word_buf.is_empty() {
                tokenized.push_str(&humanize_identifier(&word_buf));
                word_buf.clear();
            }
            tokenized.push(ch);
        }
    }
    if !word_buf.is_empty() {
        tokenized.push_str(&humanize_identifier(&word_buf));
    }

    let replacements = [
        // Cubical & HoTT Combinators
        ("PathP", " dependent path "),
        ("hcomp", " homogeneous composition "),
        ("comp", " composition "),
        ("transp", " transport "),
        ("refl", " reflexivity "),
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
        // Subscripts & Superscripts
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
        // Grouping -> natural speech pauses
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

    let mut out = tokenized;
    for (pat, spoken) in replacements {
        out = out.replace(pat, spoken);
    }

    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Splits `isContr→isProp`, `transportRefl`, and `cong-∙` into spoken mathematical words.
fn humanize_identifier(ident: &str) -> String {
    match ident {
        "i0" => return "zero".into(),
        "i1" => return "one".into(),
        "PathP" => return "dependent path".into(),
        "hcomp" => return "homogeneous composition".into(),
        "refl" => return "reflexivity".into(),
        _ => {}
    }

    let mut words = Vec::new();
    let mut cur = String::new();

    for ch in ident.chars() {
        if ch == '-' || ch == '_' {
            if !cur.is_empty() {
                words.push(expand_lemma_word(&cur));
                cur.clear();
            }
        } else if ch == '⁻' {
            if !cur.is_empty() {
                words.push(expand_lemma_word(&cur));
                cur.clear();
            }
            words.push("inverse".into());
        } else if ch.is_uppercase() && !cur.is_empty() && cur.chars().last().is_some_and(|p| p.is_lowercase()) {
            words.push(expand_lemma_word(&cur));
            cur.clear();
            cur.push(ch);
        } else {
            cur.push(ch);
        }
    }
    if !cur.is_empty() {
        words.push(expand_lemma_word(&cur));
    }

    words.join(" ")
}

fn expand_lemma_word(word: &str) -> String {
    match word.to_ascii_lowercase().as_str() {
        "contr" => "contractible".into(),
        "prop" => "proposition".into(),
        "equiv" => "equivalence".into(),
        "iso" => "isomorphism".into(),
        "refl" => "reflexivity".into(),
        "sym" => "symmetry".into(),
        "trans" => "transitivity".into(),
        "cong" => "congruence".into(),
        "subst" => "substitution".into(),
        "transport" | "transp" => "transport".into(),
        "funext" => "function extensionality".into(),
        "ua" => "univalence".into(),
        "hcomp" => "homogeneous composition".into(),
        "comp" => "composition".into(),
        "hfill" => "homogeneous filler".into(),
        "elim" => "eliminator".into(),
        "rec" => "recursor".into(),
        "ind" => "induction".into(),
        "assoc" => "associativity".into(),
        "comm" => "commutativity".into(),
        "idl" => "left identity".into(),
        "idr" => "right identity".into(),
        "invl" => "left inverse".into(),
        "invr" => "right inverse".into(),
        _ => word.to_string(),
    }
}

fn strip_module_prefixes(s: &str) -> String {
    s.replace("Agda.Primitive.", "")
        .replace("Cubical.Foundations.Prelude.", "")
        .replace("Cubical.Foundations.Equiv.", "")
        .replace("Cubical.Foundations.Isomorphism.", "")
        .replace("Cubical.Foundations.Univalence.", "")
        .replace("Cubical.Foundations.HLevels.", "")
        .replace("Cubical.Core.Everything.", "")
}

fn strip_outer_parens(mut s: &str) -> &str {
    loop {
        let trimmed = s.trim();
        if !(trimmed.starts_with('(') && trimmed.ends_with(')')) {
            return trimmed;
        }
        let mut depth = 0i32;
        let mut wraps_entire = true;
        for (idx, ch) in trimmed.char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 && idx + ch.len_utf8() < trimmed.len() {
                        wraps_entire = false;
                        break;
                    }
                }
                _ => {}
            }
        }
        if wraps_entire && depth == 0 {
            s = &trimmed[1..trimmed.len() - 1];
        } else {
            return trimmed;
        }
    }
}

fn strip_lambda_prefix(s: &str) -> Option<&str> {
    let trimmed = s.trim();
    if !(trimmed.starts_with('λ') || trimmed.starts_with('\\')) {
        return None;
    }
    split_top_level_arrow(trimmed).map(|(_, body)| body.trim())
}

fn split_top_level_arrow(s: &str) -> Option<(&str, &str)> {
    split_top_level_op(s, "→").or_else(|| split_top_level_op(s, "->"))
}

fn split_top_level_op<'a>(s: &'a str, op: &str) -> Option<(&'a str, &'a str)> {
    let mut depth = 0i32;
    for (idx, ch) in s.char_indices() {
        match ch {
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => depth = (depth - 1).max(0),
            _ if depth == 0 && s[idx..].starts_with(op) => {
                let before = &s[..idx];
                let after = &s[idx + op.len()..];
                if !before.trim().is_empty() && !after.trim().is_empty() {
                    return Some((before, after));
                }
            }
            _ => {}
        }
    }
    None
}

fn split_top_level_app(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = None;

    for (idx, ch) in s.char_indices() {
        match ch {
            '(' | '{' | '[' => {
                if start.is_none() {
                    start = Some(idx);
                }
                depth += 1;
            }
            ')' | '}' | ']' => {
                depth = (depth - 1).max(0);
            }
            c if c.is_whitespace() && depth == 0 => {
                if let Some(st) = start.take() {
                    parts.push(&s[st..idx]);
                }
            }
            _ => {
                if start.is_none() {
                    start = Some(idx);
                }
            }
        }
    }
    if let Some(st) = start {
        parts.push(&s[st..]);
    }
    parts
}
