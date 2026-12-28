---
layout: default
title: "Mini-Lecture 11: The Fundamental Group of the Circle (π₁(S¹) ≃ ℤ)"
permalink: /lectures/Lecture11/
---

[← Back to Mini-Lectures](./)

# Bonus Mini-Lecture 11: The Fundamental Group of the Circle ($\pi_1(S^1) \simeq \mathbb{Z}$)

```agda
{-# OPTIONS --cubical --guardedness --safe #-}

module Lecture11 where

open import Cubical.Foundations.Prelude
open import Cubical.Foundations.GroupoidLaws
open import Cubical.Foundations.Equiv
open import Cubical.Foundations.Isomorphism
open import Cubical.Foundations.Univalence
open import Cubical.Data.Nat using (ℕ; zero; suc)
open import Cubical.Data.Int using (ℤ; pos; negsuc; sucℤ; predℤ; sucPred; predSuc)
```

## 0. Why Path Induction Needs Encode–Decode

<div align="center" style="margin: 1.5rem 0;">
  <svg width="460" height="230" viewBox="0 0 460 230" xmlns="http://www.w3.org/2000/svg" style="background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <defs>
      <marker id="arrGreen11" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#a6e3a1"/>
      </marker>
    </defs>

    <!-- Helix cover upstairs -->
    <text x="20" y="26" fill="#cba6f7" font-size="12" font-weight="bold">Universal Cover (Cover : S¹ → Type)</text>
    <path d="M 160 120 C 260 120, 260 85, 160 85" fill="none" stroke="#a6e3a1" stroke-width="2.3" marker-end="url(#arrGreen11)"/>
    <path d="M 160 85 C 260 85, 260 50, 160 50" fill="none" stroke="#a6e3a1" stroke-width="2.3" marker-end="url(#arrGreen11)"/>

    <!-- Fiber ℤ points over base -->
    <line x1="160" y1="32" x2="160" y2="140" stroke="#cba6f7" stroke-width="1.5" stroke-dasharray="3 3"/>
    <circle cx="160" cy="120" r="4" fill="#f9e2af"/>
    <text x="115" y="124" fill="#f9e2af" font-size="12">pos 0</text>
    <circle cx="160" cy="85" r="4" fill="#f9e2af"/>
    <text x="115" y="89" fill="#f9e2af" font-size="12">pos 1</text>
    <circle cx="160" cy="50" r="4" fill="#f9e2af"/>
    <text x="115" y="54" fill="#f9e2af" font-size="12">pos 2</text>

    <text x="255" y="88" fill="#a6e3a1" font-size="12">transport along loop = sucℤ</text>

    <!-- Base circle S¹ downstairs -->
    <ellipse cx="205" cy="185" rx="45" ry="20" fill="none" stroke="#89dceb" stroke-width="2.2"/>
    <circle cx="160" cy="185" r="4.5" fill="#f9e2af"/>
    <text x="115" y="189" fill="#f9e2af" font-size="12" font-weight="bold">base</text>
    <text x="262" y="189" fill="#89dceb" font-size="12" font-weight="bold">Base S¹</text>
  </svg>
</div>

In classical algebraic topology, proving that the fundamental group of the circle is isomorphic to the integers ($\pi_1(S^1) \cong \mathbb{Z}$) requires lifting paths to the universal cover $\mathbb{R} \to S^1$. In synthetic HoTT, we prove the stronger equivalence on the **loop space**:
$$\Omega(S^1, \text{base}) :\equiv (\text{base} \equiv \text{base}) \simeq \mathbb{Z}$$

Why can't we prove this directly by path induction (`J`) on `p : base ≡ base`? Because `J` only applies to paths whose right endpoint is a **free variable** `x : S¹`. Licata and Shulman's **encode–decode method** solves this in two steps:
1. Replace the fixed type `base ≡ base` with the dependent path family `λ x → (base ≡ x)` over `x : S¹`.
2. Build a matching fibration `Cover : S¹ → Type` (the **universal cover** of $S^1$) whose fiber over `base` is `ℤ` and whose transport along `loop` shifts integers by `+1` via **Univalence** (`ua sucEquiv`).

```agda
data S¹ : Type where
  base : S¹
  loop : base ≡ base

-- Integer successor is an equivalence `ℤ ≃ ℤ` with inverse `predℤ`
sucEquiv : ℤ ≃ ℤ
sucEquiv = isoToEquiv (iso sucℤ predℤ sucPred predSuc)

-- The universal cover of S¹: a fibration with fiber ℤ over `base`
-- and monodromy `ua sucEquiv` around `loop`
Cover : S¹ → Type
Cover base     = ℤ
Cover (loop i) = ua sucEquiv i
```

## 1. Winding Paths (`wind`) and `encode`

To map between `(x : S¹) → (base ≡ x)` and `(x : S¹) → Cover x`:
* **`wind : ℤ → base ≡ base`** takes an integer $n$ (the **winding number**) and wraps around `loop` $n$ times counter-clockwise for positive integers or clockwise (`sym loop`) for negative integers.
* **`encode : {x : S¹} → base ≡ x → Cover x`** transports `pos 0 : Cover base` along any path `p : base ≡ x` to compute its total winding number.

```agda
wind : ℤ → base ≡ base
wind (pos zero)       = refl
wind (pos (suc n))    = wind (pos n) ∙ loop
wind (negsuc zero)    = sym loop
wind (negsuc (suc n)) = wind (negsuc n) ∙ sym loop

encode : {x : S¹} → base ≡ x → Cover x
encode p = subst Cover p (pos 0)
```

## 2. Decoding Along the Circle (`decode`)

Next, we extend `wind : ℤ → base ≡ base` to a dependent function `decode : (x : S¹) → Cover x → base ≡ x` over all `x : S¹`. Over `loop i`, we must supply a dependent path `decodeLoop` showing that transporting `n` backward across `ua sucEquiv`, applying `wind`, and composing with `loop` equals `wind n`.

```agda
-- Helper lemma: winding `sucℤ n` times equals winding `n` times followed by `loop`
windSuc : (n : ℤ) → wind (sucℤ n) ≡ wind n ∙ loop
windSuc (pos n)          = refl
windSuc (negsuc zero)    = sym (lCancel loop)
windSuc (negsuc (suc n)) =
  wind (negsuc n)                              ≡⟨ rUnit (wind (negsuc n)) ⟩
  wind (negsuc n) ∙ (refl {x = base})          ≡⟨ cong (wind (negsuc n) ∙_) (sym (lCancel loop)) ⟩
  wind (negsuc n) ∙ (sym loop ∙ loop)          ≡⟨ assoc (wind (negsuc n)) (sym loop) loop ⟩
  (wind (negsuc n) ∙ sym loop) ∙ loop          ∎

-- Dependent path over `loop` in `Cover x → base ≡ x`
decodeLoop : PathP (λ i → Cover (loop i) → base ≡ loop i) wind wind
decodeLoop = toPathP (funExt λ n →
  subst (λ y → base ≡ y) loop (wind (transport (sym (ua sucEquiv)) n))
    ≡⟨ cong (λ p → p ∙ loop) (cong wind (uaβ (invEquiv sucEquiv) n)) ⟩
  wind (predℤ n) ∙ loop
    ≡⟨ sym (windSuc (predℤ n)) ⟩
  wind (sucℤ (predℤ n))
    ≡⟨ cong wind (sucPred n) ⟩
  wind n ∎)

decode : (x : S¹) → Cover x → base ≡ x
decode base     = wind
decode (loop i) = decodeLoop i
```

## 3. Exercises & Solutions: Completing the Equivalence

### Exercise 11.1: `decode` after `encode` is the Identity
Because `decodeEncode` is stated for an arbitrary right endpoint `x : S¹`, path induction (`J`) reduces `p : base ≡ x` immediately to `refl` at `base`.

```agda
decodeEncode : {x : S¹} (p : base ≡ x) → decode x (encode p) ≡ p
decodeEncode = J (λ x p → decode x (encode p) ≡ p) (cong wind (substRefl {B = Cover} {x = base} (pos 0)))
```

### Exercise 11.2: `encode` after `wind` is the Identity on `ℤ`
Prove by case analysis on `n : ℤ` that transporting `pos 0` along `wind n` recovers `n`. Each inductive step splits transport across `_∙_` via `substComp` and evaluates transport along `loop` via `uaβ`.

```agda
substComp : {A : Type} (P : A → Type) {x y z : A} (p : x ≡ y) (q : y ≡ z) (u : P x)
          → subst P (p ∙ q) u ≡ subst P q (subst P p u)
substComp P p q u =
  J (λ z' q' → subst P (p ∙ q') u ≡ subst P q' (subst P p u))
    (cong (λ r → subst P r u) (sym (rUnit p)) ∙ sym (substRefl {B = P} (subst P p u)))
    q

encodeWind : (n : ℤ) → encode (wind n) ≡ n
encodeWind (pos zero)    = substRefl {B = Cover} {x = base} (pos 0)
encodeWind (pos (suc n)) =
  subst Cover (wind (pos n) ∙ loop) (pos 0)
    ≡⟨ substComp Cover (wind (pos n)) loop (pos 0) ⟩
  subst Cover loop (encode (wind (pos n)))
    ≡⟨ cong (subst Cover loop) (encodeWind (pos n)) ⟩
  subst Cover loop (pos n)
    ≡⟨ uaβ sucEquiv (pos n) ⟩
  pos (suc n) ∎
encodeWind (negsuc zero) =
  subst Cover (sym loop) (pos 0)
    ≡⟨ uaβ (invEquiv sucEquiv) (pos 0) ⟩
  negsuc zero ∎
encodeWind (negsuc (suc n)) =
  subst Cover (wind (negsuc n) ∙ sym loop) (pos 0)
    ≡⟨ substComp Cover (wind (negsuc n)) (sym loop) (pos 0) ⟩
  subst Cover (sym loop) (encode (wind (negsuc n)))
    ≡⟨ cong (subst Cover (sym loop)) (encodeWind (negsuc n)) ⟩
  subst Cover (sym loop) (negsuc n)
    ≡⟨ uaβ (invEquiv sucEquiv) (negsuc n) ⟩
  negsuc (suc n) ∎
```

### Exercise 11.3: Assemble $\Omega(S^1, \text{base}) \simeq \mathbb{Z}$
Combine `encode`, `wind`, `encodeWind`, and `decodeEncode` via `isoToEquiv` to establish the equivalence `(base ≡ base) ≃ ℤ`. (Because `ℤ` is a homotopy set, its 0-truncation $\pi_1(S^1) :\equiv \|\Omega(S^1, \text{base})\|_0$ is also `ℤ`.)

```agda
ΩS¹≃ℤ : (base ≡ base) ≃ ℤ
ΩS¹≃ℤ = isoToEquiv (iso encode wind encodeWind decodeEncode)
```

---

[← Lecture 10](Lecture10) • [Lecture 12 →](Lecture12).
