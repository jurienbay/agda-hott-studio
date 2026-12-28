---
layout: default
title: Agda HoTT Studio
---

<div align="center">
  <img src="assets/agda-hott-studio.svg" alt="Loki — Homotopy Equivalence from Puppy to Donut" width="160" height="160" />
  <h1>Agda HoTT Studio (<code>agda-hott-studio</code>)</h1>
  <p>
    An interactive theorem-proving environment for <strong>Cubical Agda</strong>, <strong>Homotopy Type Theory (HoTT)</strong>, and <strong>synthetic differential geometry</strong>.
  </p>
  <p>
    <a href="guide"><strong>Interactive HoTT Guide</strong></a> &bull;
    <a href="lectures/"><strong>HoTT Mini-Lectures</strong></a> &bull;
    <a href="examples/"><strong>Examples</strong></a> &bull;
    <a href="keybindings"><strong>Keybindings &amp; Unicode</strong></a>
  </p>
</div>

---

## Overview

`agda-hott-studio` is a Rust frontend for Agda's `--interaction-json` protocol designed for higher-dimensional type theory and mathematical physics formalizations. It pairs a **Ratatui terminal interface** (`--tui`) with a **hardware-accelerated `wgpu` / `egui` desktop interface** (`--gui`) over a shared proof engine.

### Key Capabilities

* **Cubical & HoTT Awareness:** Displays expected goal types, local contexts, and Cubical interval boundary conditions (`⊢ i = i0 → ...`, `⊢ i = i1 → ...`) whenever the cursor enters an interaction hole.
* **Interactive Proof Tactics:** Integrates directly with Agda's refiner, Agsy proof search, variable case-splitting, dependent helper-lemma signature synthesis, expression normalization, and type inference.
* **Cohesive HoTT & Physics Unicode (`\`):** Searchable symbol expansion for paths (`≡`, `∼`, `□`), cohesive modalities (`♭`, `♯`, `◯`), and differential geometry/physics operators (`∂`, `∇`, `⊗`, `ℏ`).
* **Project & Library Navigation:** Multi-buffer tabs, fuzzy declaration outlines, module creation/switching, and `F12` go-to-definition into installed library sources such as `agda-cubical`.
* **Cross-Platform GPU Acceleration:** Native Metal, Vulkan, and DirectX 12 rendering via `wgpu` in `--gui` mode, plus full mouse-wheel and scrollbar support in `--tui` mode.
