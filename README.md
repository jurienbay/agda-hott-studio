<div align="center">
  <img src="assets/agda-hott-studio.svg" alt="Loki — Homotopy Equivalence from Puppy to Donut" width="144" height="144" />
  <h1>Agda HoTT Studio (<code>agda-hott-studio</code>)</h1>
  <p>
    An interactive theorem-proving environment for <strong>Cubical Agda</strong>, <strong>Homotopy Type Theory (HoTT)</strong>, and <strong>synthetic differential geometry</strong>.
  </p>
</div>

## Overview

`agda-hott-studio` is a Rust frontend for Agda's `--interaction-json` protocol built specifically for higher-dimensional type theory and mathematical physics formalizations. It pairs a lightweight **Ratatui terminal interface** (`--studio`) with a **native `egui` desktop interface** (`--gui`) over a shared proof-state engine.

### Core Capabilities

* **Cubical & HoTT Awareness:** Displays expected goal types, local contexts, and Cubical interval boundary conditions (`⊢ i = i0 → ...`, `⊢ i = i1 → ...`) whenever the cursor enters an interaction hole.
* **Interactive Proof Tactics:** Integrates directly with Agda's refiner, Agsy proof search, variable case-splitting, dependent helper-lemma signature synthesis, expression normalization, and type inference.
* **Cohesive HoTT & Physics Unicode (`\`):** Built-in searchable symbol expansion for paths (`≡`, `∼`, `□`), cohesive modalities (`♭`, `♯`, `◯`), and differential geometry/physics operators (`∂`, `∇`, `⊗`, `ℏ`).
* **Project & Library Navigation:** Multi-buffer tabs, fuzzy declaration outlines, module creation/switching, and `F12` go-to-definition into installed library sources such as `agda-cubical`.
* **Customizable Keybindings:** Driven by `agda-hott-studio.toml` across both terminal and desktop frontends.

## Documentation & License

* See `man 1 agda-hott-studio` for command-line flags, configuration, and keybindings.
* See `man 7 agda-hott-tutorial` for a hands-on introduction to Cubical Agda, higher inductive types, and synthetic differential geometry.
* Released under the [AGPL License](LICENSE). See [CONTRIBUTORS](CONTRIBUTORS).
