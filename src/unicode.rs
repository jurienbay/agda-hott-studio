#[derive(Debug, Clone, Copy)]
pub struct SymbolEntry {
    pub seq: &'static str,
    pub sym: &'static str,
    pub desc: &'static str,
    pub auto_expand: bool,
}

pub const HOTT_SYMBOLS: &[SymbolEntry] = &[
    // Arrows & Functions
    SymbolEntry { seq: "to", sym: "→", desc: "function / arrow", auto_expand: true },
    SymbolEntry { seq: "->", sym: "→", desc: "arrow shorthand", auto_expand: true },
    SymbolEntry { seq: "<-", sym: "←", desc: "left arrow", auto_expand: true },
    SymbolEntry { seq: "=>", sym: "⇒", desc: "double arrow", auto_expand: true },
    SymbolEntry { seq: "<=>", sym: "⇔", desc: "iff arrow", auto_expand: true },
    SymbolEntry { seq: "mapsto", sym: "↦", desc: "maps to", auto_expand: true },
    SymbolEntry { seq: "lambda", sym: "λ", desc: "abstraction", auto_expand: true },
    SymbolEntry { seq: "Gl", sym: "λ", desc: "lambda (Agda style)", auto_expand: false },

    // Paths, Equality & Homotopies
    SymbolEntry { seq: "==", sym: "≡", desc: "path / identity type", auto_expand: true },
    SymbolEntry { seq: "~", sym: "∼", desc: "homotopy / pointwise eq", auto_expand: false },
    SymbolEntry { seq: "simeq", sym: "≃", desc: "equivalence", auto_expand: true },
    SymbolEntry { seq: "cong", sym: "≅", desc: "isomorphism", auto_expand: true },
    SymbolEntry { seq: "neq", sym: "≠", desc: "inequality", auto_expand: true },
    SymbolEntry { seq: "bullet", sym: "∙", desc: "path concatenation", auto_expand: true },
    SymbolEntry { seq: "sq", sym: "□", desc: "filler / square / box", auto_expand: false },
    SymbolEntry { seq: "sqcup", sym: "⊔", desc: "universe level max", auto_expand: true },
    SymbolEntry { seq: "wedge", sym: "∧", desc: "cubical min / meet", auto_expand: true },
    SymbolEntry { seq: "vee", sym: "∨", desc: "cubical max / join", auto_expand: true },
    SymbolEntry { seq: "neg", sym: "¬", desc: "negation / reversal", auto_expand: false },
    SymbolEntry { seq: "i0", sym: "i0", desc: "interval endpoint 0", auto_expand: false },
    SymbolEntry { seq: "i1", sym: "i1", desc: "interval endpoint 1", auto_expand: false },

    // Quantifiers & Type Formers
    SymbolEntry { seq: "forall", sym: "∀", desc: "dependent product", auto_expand: true },
    SymbolEntry { seq: "exists", sym: "∃", desc: "mere existence", auto_expand: true },
    SymbolEntry { seq: "Sigma", sym: "Σ", desc: "dependent sum", auto_expand: true },
    SymbolEntry { seq: "Pi", sym: "Π", desc: "dependent product", auto_expand: true },
    SymbolEntry { seq: "times", sym: "×", desc: "product type", auto_expand: false },
    SymbolEntry { seq: "uplus", sym: "⊎", desc: "coproduct / sum", auto_expand: true },
    SymbolEntry { seq: "top", sym: "⊤", desc: "unit type", auto_expand: true },
    SymbolEntry { seq: "bot", sym: "⊥", desc: "empty type", auto_expand: true },

    // Cohesive HoTT, Modalities & Differential Geometry
    SymbolEntry { seq: "flat", sym: "♭", desc: "flat / discrete modality", auto_expand: true },
    SymbolEntry { seq: "sharp", sym: "♯", desc: "sharp / codiscrete modality", auto_expand: true },
    SymbolEntry { seq: "bigcirc", sym: "◯", desc: "shape / de Rham modality", auto_expand: true },
    SymbolEntry { seq: "partial", sym: "∂", desc: "boundary / exterior deriv", auto_expand: true },
    SymbolEntry { seq: "nabla", sym: "∇", desc: "connection / covariant deriv", auto_expand: true },
    SymbolEntry { seq: "int", sym: "∫", desc: "integral / coend", auto_expand: false },
    SymbolEntry { seq: "oint", sym: "∮", desc: "holonomy / contour integral", auto_expand: true },

    // Algebra, Categories & Physics Operators
    SymbolEntry { seq: "o", sym: "∘", desc: "composition", auto_expand: false },
    SymbolEntry { seq: "otimes", sym: "⊗", desc: "tensor product", auto_expand: true },
    SymbolEntry { seq: "oplus", sym: "⊕", desc: "direct sum", auto_expand: true },
    SymbolEntry { seq: "dagger", sym: "†", desc: "adjoint / dagger", auto_expand: true },
    SymbolEntry { seq: "hbar", sym: "ℏ", desc: "reduced Planck constant", auto_expand: true },
    SymbolEntry { seq: "ell", sym: "ℓ", desc: "universe level", auto_expand: true },
    SymbolEntry { seq: "in", sym: "∈", desc: "membership", auto_expand: false },
    SymbolEntry { seq: "subseteq", sym: "⊆", desc: "subobject / subset", auto_expand: true },

    // Subscripts (`\_0`..`\_9`, `\_i`, `\_n`, etc.)
    SymbolEntry { seq: "_0", sym: "₀", desc: "subscript 0", auto_expand: true },
    SymbolEntry { seq: "_1", sym: "₁", desc: "subscript 1", auto_expand: true },
    SymbolEntry { seq: "_2", sym: "₂", desc: "subscript 2", auto_expand: true },
    SymbolEntry { seq: "_3", sym: "₃", desc: "subscript 3", auto_expand: true },
    SymbolEntry { seq: "_4", sym: "₄", desc: "subscript 4", auto_expand: true },
    SymbolEntry { seq: "_5", sym: "₅", desc: "subscript 5", auto_expand: true },
    SymbolEntry { seq: "_6", sym: "₆", desc: "subscript 6", auto_expand: true },
    SymbolEntry { seq: "_7", sym: "₇", desc: "subscript 7", auto_expand: true },
    SymbolEntry { seq: "_8", sym: "₈", desc: "subscript 8", auto_expand: true },
    SymbolEntry { seq: "_9", sym: "₉", desc: "subscript 9", auto_expand: true },
    SymbolEntry { seq: "_i", sym: "ᵢ", desc: "subscript i", auto_expand: true },
    SymbolEntry { seq: "_j", sym: "ⱼ", desc: "subscript j", auto_expand: true },
    SymbolEntry { seq: "_k", sym: "ₖ", desc: "subscript k", auto_expand: true },
    SymbolEntry { seq: "_n", sym: "ₙ", desc: "subscript n", auto_expand: true },
    SymbolEntry { seq: "_m", sym: "ₘ", desc: "subscript m", auto_expand: true },
    SymbolEntry { seq: "_a", sym: "ₐ", desc: "subscript a", auto_expand: true },
    SymbolEntry { seq: "_e", sym: "ₑ", desc: "subscript e", auto_expand: true },
    SymbolEntry { seq: "_o", sym: "ₒ", desc: "subscript o", auto_expand: true },
    SymbolEntry { seq: "_x", sym: "ₓ", desc: "subscript x", auto_expand: true },
    SymbolEntry { seq: "_+", sym: "₊", desc: "subscript +", auto_expand: true },
    SymbolEntry { seq: "_-", sym: "₋", desc: "subscript -", auto_expand: true },
    SymbolEntry { seq: "_=", sym: "₌", desc: "subscript =", auto_expand: true },

    // Superscripts (`\^0`..`\^9`, `\^-`, `\^n`, `\^i`)
    SymbolEntry { seq: "^0", sym: "⁰", desc: "superscript 0", auto_expand: true },
    SymbolEntry { seq: "^1", sym: "¹", desc: "superscript 1", auto_expand: true },
    SymbolEntry { seq: "^2", sym: "²", desc: "superscript 2", auto_expand: true },
    SymbolEntry { seq: "^3", sym: "³", desc: "superscript 3", auto_expand: true },
    SymbolEntry { seq: "^4", sym: "⁴", desc: "superscript 4", auto_expand: true },
    SymbolEntry { seq: "^5", sym: "⁵", desc: "superscript 5", auto_expand: true },
    SymbolEntry { seq: "^6", sym: "⁶", desc: "superscript 6", auto_expand: true },
    SymbolEntry { seq: "^7", sym: "⁷", desc: "superscript 7", auto_expand: true },
    SymbolEntry { seq: "^8", sym: "⁸", desc: "superscript 8", auto_expand: true },
    SymbolEntry { seq: "^9", sym: "⁹", desc: "superscript 9", auto_expand: true },
    SymbolEntry { seq: "^-", sym: "⁻", desc: "superscript - (inverse)", auto_expand: true },
    SymbolEntry { seq: "^+", sym: "⁺", desc: "superscript +", auto_expand: true },
    SymbolEntry { seq: "^n", sym: "ⁿ", desc: "superscript n", auto_expand: true },
    SymbolEntry { seq: "^i", sym: "ⁱ", desc: "superscript i", auto_expand: true },

    // Common Greek Letters
    SymbolEntry { seq: "alpha", sym: "α", desc: "alpha", auto_expand: true },
    SymbolEntry { seq: "beta", sym: "β", desc: "beta", auto_expand: true },
    SymbolEntry { seq: "gamma", sym: "γ", desc: "gamma", auto_expand: true },
    SymbolEntry { seq: "Gamma", sym: "Γ", desc: "context / Gamma", auto_expand: true },
    SymbolEntry { seq: "delta", sym: "δ", desc: "delta", auto_expand: true },
    SymbolEntry { seq: "Delta", sym: "Δ", desc: "simplex / Laplacian", auto_expand: true },
    SymbolEntry { seq: "epsilon", sym: "ε", desc: "epsilon", auto_expand: true },
    SymbolEntry { seq: "theta", sym: "θ", desc: "theta", auto_expand: true },
    SymbolEntry { seq: "mu", sym: "μ", desc: "mu", auto_expand: true },
    SymbolEntry { seq: "nu", sym: "ν", desc: "nu", auto_expand: true },
    SymbolEntry { seq: "pi", sym: "π", desc: "homotopy group / pi", auto_expand: false },
    SymbolEntry { seq: "rho", sym: "ρ", desc: "rho", auto_expand: true },
    SymbolEntry { seq: "sigma", sym: "σ", desc: "sigma", auto_expand: true },
    SymbolEntry { seq: "tau", sym: "τ", desc: "tau", auto_expand: true },
    SymbolEntry { seq: "phi", sym: "φ", desc: "face / phase", auto_expand: true },
    SymbolEntry { seq: "psi", sym: "ψ", desc: "state / section", auto_expand: true },
    SymbolEntry { seq: "omega", sym: "ω", desc: "differential form / omega", auto_expand: true },
    SymbolEntry { seq: "Omega", sym: "Ω", desc: "loop space / Omega", auto_expand: true },
];

pub struct UnicodeInput {
    buffer: Option<String>,
    selected_idx: usize,
}

fn filter_symbols(prefix: &str) -> Vec<&'static SymbolEntry> {
    HOTT_SYMBOLS
        .iter()
        .filter(|entry| entry.seq.starts_with(prefix))
        .collect()
}

impl UnicodeInput {
    pub fn new() -> Self {
        Self {
            buffer: None,
            selected_idx: 0,
        }
    }

    pub fn is_active(&self) -> bool {
        self.buffer.is_some()
    }

    pub fn active_seq(&self) -> Option<&str> {
        self.buffer.as_deref()
    }

    pub fn selected_index(&self) -> usize {
        self.selected_idx
    }

    /// Returns all entries matching the current prefix (all symbols if buffer is empty `""`).
    pub fn candidates(&self) -> Vec<&'static SymbolEntry> {
        match &self.buffer {
            Some(seq) => filter_symbols(seq),
            None => Vec::new(),
        }
    }

    pub fn select_next(&mut self) {
        let len = self.candidates().len();
        if len > 0 {
            self.selected_idx = (self.selected_idx + 1) % len;
        }
    }

    pub fn select_prev(&mut self) {
        let len = self.candidates().len();
        if len > 0 {
            self.selected_idx = if self.selected_idx == 0 {
                len - 1
            } else {
                self.selected_idx - 1
            };
        }
    }

    /// Commits the currently highlighted candidate in the popup.
    pub fn commit_selected(&mut self) -> Option<String> {
        let matches = self.candidates();
        let chosen = matches
            .get(self.selected_idx)
            .or_else(|| matches.first())
            .map(|e| e.sym.to_string());
        if chosen.is_some() {
            self.buffer = None;
            self.selected_idx = 0;
        }
        chosen
    }

    pub fn cancel(&mut self) -> Option<String> {
        let seq = self.buffer.take()?;
        self.selected_idx = 0;
        Some(format!("\\{}", seq))
    }

    /// Processes a character. Returns `Some(text_to_insert)` when resolved,
    /// or `None` if still accumulating a `\` sequence.
    pub fn push(&mut self, c: char) -> Option<String> {
        if let Some(ref mut seq) = self.buffer {
            if c == ' ' || c == '\n' {
                let matches = filter_symbols(seq);
                let resolved = if let Some(exact) = matches.iter().find(|e| e.seq == seq.as_str()) {
                    exact.sym.to_string()
                } else if let Some(sel) = matches.get(self.selected_idx) {
                    sel.sym.to_string()
                } else {
                    format!("\\{}{}", seq, c)
                };
                self.buffer = None;
                self.selected_idx = 0;
                return Some(resolved);
            }

            seq.push(c);
            self.selected_idx = 0;

            let matches = filter_symbols(seq);
            // Auto-expand immediately if there is a single exact match marked `auto_expand`
            if matches.len() == 1 && matches[0].seq == seq.as_str() && matches[0].auto_expand {
                let sym = matches[0].sym.to_string();
                self.buffer = None;
                return Some(sym);
            }
            None
        } else if c == '\\' {
            self.buffer = Some(String::new());
            self.selected_idx = 0;
            None
        } else {
            Some(c.to_string())
        }
    }

    /// Handles backspace. Returns `true` if the unicode buffer consumed the backspace.
    pub fn backspace(&mut self) -> bool {
        if let Some(ref mut seq) = self.buffer {
            if seq.pop().is_none() {
                self.buffer = None;
            }
            self.selected_idx = 0;
            true
        } else {
            false
        }
    }
}
