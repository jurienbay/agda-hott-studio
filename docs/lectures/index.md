---
layout: default
title: HoTT Mini-Lectures in Cubical Agda
---

<p><a href="../">&larr; Back to Home</a></p>

# HoTT Mini-Lectures in Cubical Agda

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 320" width="400" height="320">
  <style>
    @keyframes tail-wiggle {
      0%, 100% { transform: rotate(-10deg); }
      50% { transform: rotate(14deg); }
    }
    @keyframes ear-twitch {
      0%, 72%, 100% { transform: rotate(0deg); }
      78% { transform: rotate(-9deg); }
      84% { transform: rotate(4deg); }
      90% { transform: rotate(-5deg); }
    }
    @keyframes bubble-occasional-bounce {
      0% { transform: scale(0.75) translate(-14px, 14px); opacity: 0; }
      4% { transform: scale(1.06) translate(3px, -4px); opacity: 1; }
      6% { transform: scale(0.98) translate(-1px, 1px); opacity: 1; }
      8%, 88% { transform: scale(1) translate(0, 0); opacity: 1; }
      91% { transform: scale(0.93) translate(-4px, 4px); opacity: 1; }
      94% { transform: scale(1.06) translate(3px, -4px); opacity: 1; }
      97% { transform: scale(0.98) translate(-1px, 1px); opacity: 1; }
      100% { transform: scale(1) translate(0, 0); opacity: 1; }
    }
    @keyframes eye-blink {
      0%, 44%, 48%, 94%, 98%, 100% { transform: scaleY(1); }
      46%, 96% { transform: scaleY(0.08); }
    }

    #dog-tail {
      transform-origin: 103px 206px;
      animation: tail-wiggle 0.45s ease-in-out infinite;
    }
    #pointy-ear {
      transform-origin: 155px 136px;
      animation: ear-twitch 2.8s ease-in-out infinite;
    }
    #speech-bubble {
      transform-origin: 250px 160px;
      animation: bubble-occasional-bounce 11s ease-in-out infinite;
    }
    #left-eye {
      transform-origin: 163px 158px;
      animation: eye-blink 4s ease-in-out infinite;
    }
    #right-eye {
      transform-origin: 202px 158px;
      animation: eye-blink 4s ease-in-out infinite;
    }
  </style>

  <!-- Speech Bubble (Sprinkled Donut Theme) -->
  <g id="speech-bubble">
    <!-- Frosting Pink Bubble Body -->
    <path d="M 245 45
             H 375
             A 20 20 0 0 1 395 65
             V 115
             A 20 20 0 0 1 375 135
             H 285
             L 250 160
             L 262 135
             H 245
             A 20 20 0 0 1 225 115
             V 65
             A 20 20 0 0 1 245 45 Z"
          fill="#FF9EBB" stroke="#5C3A21" stroke-width="3.5" stroke-linejoin="round" />

    <!-- Inner Cream Highlight -->
    <path d="M 248 53 H 372 A 13 13 0 0 1 385 66 V 114 A 13 13 0 0 1 372 127 H 248 A 13 13 0 0 1 235 114 V 66 A 13 13 0 0 1 248 53 Z"
          fill="#FFF5E4" stroke="#FF7096" stroke-width="2" />

    <!-- Pastel Sprinkles -->
    <rect x="246" y="61" width="9" height="4" rx="2" fill="#5CE1E6" transform="rotate(-25 246 61)" />
    <rect x="282" y="57" width="9" height="4" rx="2" fill="#FFD166" transform="rotate(20 282 57)" />
    <rect x="335" y="60" width="9" height="4" rx="2" fill="#B8F2E6" transform="rotate(-15 335 60)" />
    <rect x="368" y="62" width="9" height="4" rx="2" fill="#C77DFF" transform="rotate(35 368 62)" />

    <rect x="243" y="109" width="9" height="4" rx="2" fill="#FF7096" transform="rotate(30 243 109)" />
    <rect x="278" y="117" width="9" height="4" rx="2" fill="#5CE1E6" transform="rotate(-20 278 117)" />
    <rect x="328" y="116" width="9" height="4" rx="2" fill="#FFD166" transform="rotate(15 328 116)" />
    <rect x="365" y="110" width="9" height="4" rx="2" fill="#80ED99" transform="rotate(-35 365 110)" />

    <text x="310" y="85" font-family="system-ui, -apple-system, sans-serif" font-size="18" font-weight="bold" fill="#5C3A21" text-anchor="middle">
      <tspan x="310" dy="0">Learn HoTT</tspan>
      <tspan x="310" dy="22">Holy Shit!</tspan>
    </text>
  </g>

  <!-- Dog -->
  <g id="little-dog">
    <!-- Shorter Tail with Small Curl at the Tip (Animated) -->
    <g id="dog-tail">
      <path d="M 103 206 C 88 205, 76 193, 78 180 C 79 172, 89 172, 88 180"
            fill="none" stroke="#5C3A21" stroke-width="15" stroke-linecap="round" />
      <path d="M 103 206 C 88 205, 76 193, 78 180 C 79 172, 89 172, 88 180"
            fill="none" stroke="#C68B59" stroke-width="8" stroke-linecap="round" />
    </g>

    <!-- Far Back Leg -->
    <rect x="108" y="232" width="16" height="44" rx="8" fill="#A66E38" stroke="#5C3A21" stroke-width="3.5" />
    <path d="M 108 269 Q 116 265 124 269" fill="none" stroke="#5C3A21" stroke-width="2.5" stroke-linecap="round" />

    <!-- Far Front Leg -->
    <rect x="160" y="232" width="16" height="44" rx="8" fill="#A66E38" stroke="#5C3A21" stroke-width="3.5" />
    <path d="M 160 269 Q 168 265 176 269" fill="none" stroke="#5C3A21" stroke-width="2.5" stroke-linecap="round" />

    <!-- Compact Standing Body -->
    <rect x="98" y="195" width="99" height="52" rx="26" fill="#D99B66" stroke="#5C3A21" stroke-width="3.5" />

    <!-- Belly Patch -->
    <path d="M 124 245 Q 148 248 170 242 Q 160 228 134 232 Z" fill="#FFF5E4" />

    <!-- Near Back Leg -->
    <path d="M 118 222 C 114 238, 122 245, 124 252 L 124 270 A 8 8 0 0 0 140 270 L 140 236 C 140 225, 132 218, 118 222 Z"
          fill="#D99B66" stroke="#5C3A21" stroke-width="3.5" stroke-linejoin="round" />
    <path d="M 124 271 Q 132 266 140 271" fill="none" stroke="#5C3A21" stroke-width="2.5" stroke-linecap="round" />

    <!-- Near Front Leg -->
    <rect x="175" y="226" width="17" height="52" rx="8.5" fill="#D99B66" stroke="#5C3A21" stroke-width="3.5" />
    <path d="M 175 271 Q 183.5 266 192 271" fill="none" stroke="#5C3A21" stroke-width="2.5" stroke-linecap="round" />

    <!-- Collar (Matching Strawberry Frosting & Sprinkle Tag) -->
    <path d="M 156 196 Q 178 214 198 206" fill="none" stroke="#FF7096" stroke-width="8" stroke-linecap="round" />
    <path d="M 156 196 Q 178 214 198 206" fill="none" stroke="#5C3A21" stroke-width="3.5" stroke-linecap="round" />
    <circle cx="184" cy="214" r="6" fill="#5CE1E6" stroke="#5C3A21" stroke-width="2.5" />

    <!-- Left Ear (Softer, Rounded Pointy Ear with Twitch Animation) -->
    <g id="pointy-ear">
      <path d="M 142 145 C 132 118, 122 92, 130 88 C 138 84, 156 108, 168 128 Z"
            fill="#A66E38" stroke="#5C3A21" stroke-width="3.5" stroke-linejoin="round" />
      <path d="M 145 140 C 137 120, 130 100, 135 97 C 140 94, 152 112, 161 128 Z"
            fill="#FF9EBB" />
    </g>

    <!-- Head -->
    <rect x="135" y="122" width="90" height="82" rx="38" fill="#D99B66" stroke="#5C3A21" stroke-width="3.5" />

    <!-- Eye Patch (around right eye) -->
    <circle cx="202" cy="158" r="17" fill="#A66E38" />

    <!-- Right Ear (Folded) -->
    <path d="M 205 126 Q 238 122 242 152 Q 228 162 218 148 Q 212 140 205 126 Z"
          fill="#A66E38" stroke="#5C3A21" stroke-width="3.5" stroke-linejoin="round" />

    <!-- Muzzle -->
    <ellipse cx="183" cy="176" rx="23" ry="16" fill="#FFF5E4" stroke="#5C3A21" stroke-width="3" />

    <!-- Eyes (Animated Blink) -->
    <g id="left-eye">
      <circle cx="163" cy="158" r="5.5" fill="#3B2314" />
      <circle cx="161.5" cy="156.5" r="1.8" fill="#ffffff" />
    </g>

    <g id="right-eye">
      <circle cx="202" cy="158" r="5.5" fill="#3B2314" />
      <circle cx="200.5" cy="156.5" r="1.8" fill="#ffffff" />
    </g>

    <!-- Nose -->
    <ellipse cx="183" cy="170" rx="7" ry="4.5" fill="#3B2314" />
    <ellipse cx="181" cy="168.5" rx="2" ry="1" fill="#ffffff" />

    <!-- Mouth & Tongue -->
    <path d="M 175 180 Q 183 186 183 175 Q 183 186 191 180" fill="none" stroke="#5C3A21" stroke-width="2.5" stroke-linecap="round" />
    <path d="M 179 182 Q 183 192 187 182 Z" fill="#FF7096" stroke="#5C3A21" stroke-width="2" />
  </g>
</svg>

A multi-part interactive curriculum tailored for **Agda HoTT Studio** (`--tui` or `--gui`).

## Quick Start in Agda HoTT Studio

1. Open any template from `docs/lectures/student/Lecture1.lagda.md` – `Lecture7.lagda.md` in `agda-hott-studio`.
2. Press `Ctrl+L` to load and typecheck the file.
3. Press `Tab` to jump into a `{!  !}` hole and inspect the goal type and Cubical interval boundaries (`⊢ i = i0`, `⊢ i = i1`).
4. Type `\` to insert HoTT Unicode symbols (`\to`, `\==`, `\~`, `\bullet`, `\Sigma`, `\Pi`, `\simeq`).

## Curriculum

### Part I: Foundations & Constructive Logic (Lectures 1–7)

| Lecture | Topic | Key Cubical Agda Concepts |
| :--- | :--- | :--- |
| [Lecture 1](Lecture1) | Types, Terms, Paths &amp; Paths of Paths | Spaces &amp; points, interval functions `I → A`, `refl`, `sym`, `_∙_`, 2-paths &amp; homotopies |
| [Lecture 2](Lecture2) | Propositions as Types, Negation &amp; Implication | Curry–Howard (`Unit`, `×`, `⊎`), `Empty` (`⊥`), `¬ A`, explosion, contrapositive &amp; triple negation |
| [Lecture 3](Lecture3) | Applying Dependent Functions to Propositions | Predicates `P : A → Type`, `Π`-types (`∀`), `Σ`-types (`∃`), dependent paths (`apd`) &amp; `subst` |
| [Lecture 4](Lecture4) | Products &amp; Conjunctions | `record _×'_`, projections, universal property `⟨_,_⟩`, currying &amp; logical conjunction ($A \land B$) |
| [Lecture 5](Lecture5) | Coproducts &amp; Disjunctions | `data _⊎'_` (`inl`, `inr`), case analysis `[_,_]`, disjunction ($A \lor B$) &amp; De Morgan's law |
| [Lecture 6](Lecture6) | Σ-Types &amp; Reconstructing the Product Type | `record Σ'`, fiberwise projection, `indΣ`, `curryΣ` &amp; reconstructing `A × B` from `Σ` |
| [Lecture 7](Lecture7) | Demonstration of the Existential Quantifier | `∃' A P = Σ' A P`, witness extraction, quantifier duality &amp; Frobenius reciprocity |

### Part II: Inductive Spaces, Univalence & Synthetic Homotopy (Lectures 8–11)

| Lecture | Topic | Key Cubical Agda Concepts |
| :--- | :--- | :--- |
| [Lecture 8](Lecture8) | Inductive Types, Natural Numbers &amp; Path Algebra | Freely generated `ℕ'`, `indℕ`, definitional vs. propositional `≡`, path algebra |
| [Lecture 9](Lecture9) | Higher Inductive Types, Transport &amp; Dependent Paths | `Interval`, `S¹`, `recS¹`, fibration transport `subst`, `PathP` &amp; `elimS¹` |
| [Lecture 10](Lecture10) | Contractibility, Equivalences &amp; Univalence | `isContr`, homotopy fibers, `A ≃ B`, `isoToEquiv`, `ua` &amp; `uaβ` |
| [Lecture 11](Lecture11) | Fundamental Group of the Circle ($\pi_1(S^1) \simeq \mathbb{Z}$) | Universal cover, `wind`, `encode` / `decode`, $\Omega(S^1, \text{base}) \simeq \mathbb{Z}$ |
| [Lecture 12](Lecture12) | Synthetic Differential Geometry, Connections &amp; Curvature | Infinitesimal disk `D`, tangent bundle `T M`, connections `∇` &amp; curvature `Curv` |
