---
layout: default
title: Keybindings & Unicode Reference
---

<p><a href="../">&larr; Back to Home</a></p>

# Keybindings &amp; Unicode Reference

All shortcuts are customizable in `agda-hott-studio.toml` (or `~/.config/agda-hott-studio/config.toml`). Press `F1` at any time inside either `--tui` or `--gui` to view your active bindings.

## Proof Tactics &amp; Inspection

| Default Key | Action |
| :--- | :--- |
| `Ctrl+L` | Save active buffer and typecheck with Agda |
| `Tab` | Jump to next `{! !}` hole and inspect goal &amp; Cubical boundaries |
| `Ctrl+B` | Insert new `{!  !}` hole |
| `Ctrl+R` | Refine or introduce into active hole |
| `Ctrl+A` | Run Agsy automated proof search |
| `Ctrl+C` | Case split on variable inside `{! var !}` |
| `Ctrl+E` | Synthesize helper lemma signature from `{! helper args !}` |
| `Alt+V` | Insert synthesized helper lemma above current declaration |
| `Ctrl+N` / `Ctrl+D` | Normalize expression / Infer expression type |
| `Alt+?` | Query why symbol under cursor is in scope |
| `Ctrl+G` | Abort active Agda command |

## Navigation, Editing &amp; Modals

| Default Key | Action |
| :--- | :--- |
| `F1` | Toggle Keybindings Help modal |
| `Shift+F1` | Toggle About &amp; GPU Renderer Info modal |
| `F12` | Go to definition (including into `agda-cubical` library) |
| `Ctrl+O` | Fuzzy declaration outline jumper |
| `Ctrl+P` | Fuzzy module switcher &amp; creator |
| `Alt+Left` / `Alt+Right` | Cycle open file tabs |
| `Ctrl+W` | Save and close active tab |
| `Ctrl+/` | Toggle `--` line comments |
| `Ctrl+Left` / `Ctrl+Right` | Jump by word boundary |
| `Ctrl+Z` / `Ctrl+Y` | Undo / Redo and reload Agda |
| `Ctrl+U` / `Ctrl+X` / `Ctrl+V` | Copy / Cut / Paste via system clipboard |
| `Ctrl+S` / `Esc` | Save file / Quit (with unsaved-buffer guard) |

## HoTT &amp; Physics Unicode (`\`)

Type `\` in either `--tui` or `--gui` to open the live symbol popup:

| Sequence | Symbol | Meaning | Sequence | Symbol | Meaning |
| :--- | :---: | :--- | :--- | :---: | :--- |
| `\to` / `\->` | `→` | Function / morphism | `\flat` | `♭` | Flat / discrete modality |
| `\==` | `≡` | Path / identity type | `\sharp` | `♯` | Sharp / codiscrete modality |
| `\~` | `∼` | Homotopy / interval reversal | `\bigcirc` | `◯` | Shape / de Rham modality |
| `\simeq` | `≃` | Equivalence | `\partial` | `∂` | Boundary / exterior derivative |
| `\bullet` | `∙` | Path concatenation | `\nabla` | `∇` | Connection / covariant derivative |
| `\sq` | `□` | Cubical filler / box | `\otimes` | `⊗` | Tensor product |
| `\Sigma` / `\Pi` | `Σ` / `Π` | Dependent sum / product | `\hbar` | `ℏ` | Reduced Planck constant |
