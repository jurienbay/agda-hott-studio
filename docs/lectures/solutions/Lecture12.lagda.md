---
layout: default
title: "Mini-Lecture 12: Synthetic Differential Geometry, Connections & Curvature"
permalink: /lectures/Lecture12/
---

[← Back to Mini-Lectures](./)

# Bonus Mini-Lecture 12: Synthetic Differential Geometry, Connections & Curvature

> **Studio Tip:** Type `\partial` for `∂`, `\nabla` for `∇`, `\Sigma` for `Σ`, `\times` for `×`, and `\cdot` for `·` in `agda-hott-studio`.

```agda
{-# OPTIONS --cubical --guardedness --safe #-}

module Lecture12 where

open import Cubical.Foundations.Prelude
open import Cubical.Data.Sigma
```

## 0. Infinitesimal Disks (`D`) and Tangent Bundles (`T M`)

In classical differential geometry, tangent vectors are defined via equivalence classes of curves or derivations on smooth functions. In **Synthetic Differential Geometry (SDG)** inside HoTT, we work over a **smooth ring** `R` equipped with **first-order infinitesimals**—numbers $d \in R$ that are so small their square vanishes ($d^2 = 0$) without forcing $d = 0$:
$$D :\equiv \Sigma[ d \in R ]\, (d \cdot d \equiv 0_R)$$

<div align="center" style="margin: 1.5rem 0;">
  <svg width="640" height="220" viewBox="0 0 640 220" xmlns="http://www.w3.org/2000/svg" style="max-width: 100%; height: auto; background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <defs>
      <marker id="arrCyan12a" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#89dceb"/>
      </marker>
      <marker id="arrGreen12a" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#a6e3a1"/>
      </marker>
    </defs>

    <text x="320" y="25" text-anchor="middle" fill="#a6e3a1" font-size="13" font-weight="bold">Synthetic Tangent Vector: v : T M  ≡  (D → M)</text>

    <!-- Left: First-order infinitesimal disk D -->
    <rect x="42" y="48" width="185" height="126" rx="8" fill="rgba(137, 220, 235, 0.08)" stroke="#89dceb" stroke-width="1.8"/>
    <text x="134.5" y="70" text-anchor="middle" fill="#89dceb" font-size="12" font-weight="bold">Infinitesimal Disk D</text>
    <text x="134.5" y="88" text-anchor="middle" fill="#8c96b2" font-size="10.5">{ d ∈ R | d · d = 0 }</text>

    <!-- Tiny segment inside D -->
    <line x1="88" y1="126" x2="180" y2="126" stroke="#89dceb" stroke-width="3"/>
    <circle cx="134" cy="126" r="4.5" fill="#f9e2af"/>
    <text x="134" y="148" text-anchor="middle" fill="#f9e2af" font-size="11.5" font-weight="bold">0D</text>
    <text x="175" y="148" text-anchor="middle" fill="#89dceb" font-size="11">d</text>

    <!-- Arrow v : D → M -->
    <line x1="242" y1="112" x2="328" y2="112" stroke="#a6e3a1" stroke-width="2.2" marker-end="url(#arrGreen12a)"/>
    <text x="285" y="100" text-anchor="middle" fill="#a6e3a1" font-size="12" font-weight="bold">v : D → M</text>

    <!-- Right: Space M with curve and tangent vector -->
    <rect x="342" y="48" width="256" height="126" rx="8" fill="rgba(203, 166, 247, 0.08)" stroke="#cba6f7" stroke-width="1.8"/>
    <text x="470" y="70" text-anchor="middle" fill="#cba6f7" font-size="12" font-weight="bold">Space M</text>

    <!-- Curve in M -->
    <path d="M 380 144 Q 465 92, 558 118" fill="none" stroke="#8c96b2" stroke-width="1.8" stroke-dasharray="4 3"/>

    <!-- Infinitesimal tangent arrow at basePt v -->
    <line x1="452" y1="115" x2="508" y2="103" stroke="#a6e3a1" stroke-width="2.8" marker-end="url(#arrGreen12a)"/>
    <circle cx="452" cy="115" r="5" fill="#f9e2af"/>
    <text x="435" y="138" text-anchor="middle" fill="#f9e2af" font-size="11.5" font-weight="bold">basePt v = v 0D</text>
    <text x="532" y="96" text-anchor="middle" fill="#a6e3a1" font-size="11" font-weight="bold">v d</text>

    <text x="320" y="198" text-anchor="middle" fill="#8c96b2" font-size="11">Because d² = 0, v(D) captures the exact first-order tangent direction without limits</text>
  </svg>
</div>

To keep this module 100% `--safe` (without top-level `postulate`s), we package the algebraic axioms of the smooth ring `R` inside a `record SmoothRing`:

```agda
record SmoothRing : Type₁ where
  field
    R : Type
    0R 1R : R
    _+_ _-_ _·_ : R → R → R
    0R-left  : (x : R) → 0R + x ≡ x
    0R-right : (x : R) → x + 0R ≡ x
    ·-zeroL  : (x : R) → 0R · x ≡ 0R
    ·-zeroR  : (x : R) → x · 0R ≡ 0R

  -- The first-order infinitesimal disk D = { d ∈ R | d² = 0 }
  D : Type
  D = Σ[ d ∈ R ] (d · d ≡ 0R)

  -- Origin 0 : D
  0D : D
  0D = 0R , ·-zeroL 0R

  -- The tangent bundle T M of any space M is the mapping space D → M
  T : Type → Type
  T M = D → M

  -- Basepoint projection π : T M → M evaluates an infinitesimal curve at 0D
  basePt : {M : Type} → T M → M
  basePt v = v 0D
```

## 1. Connections (`∇`) and Infinitesimal Parallel Transport

<div align="center" style="margin: 1.5rem 0;">
  <svg width="640" height="230" viewBox="0 0 640 230" xmlns="http://www.w3.org/2000/svg" style="max-width: 100%; height: auto; background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <defs>
      <marker id="arrCyan12b" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#89dceb"/>
      </marker>
      <marker id="arrGreen12b" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#a6e3a1"/>
      </marker>
    </defs>

    <text x="320" y="25" text-anchor="middle" fill="#cba6f7" font-size="13" font-weight="bold">Connection ∇: Infinitesimal Parallel Transport Across Fibers</text>

    <!-- Left fiber E x -->
    <line x1="170" y1="45" x2="170" y2="152" stroke="#cba6f7" stroke-width="2.2"/>
    <text x="170" y="38" text-anchor="middle" fill="#cba6f7" font-size="12" font-weight="bold">Fiber E x</text>

    <!-- Right fiber E (x + fst d) -->
    <line x1="470" y1="45" x2="470" y2="152" stroke="#cba6f7" stroke-width="2.2"/>
    <text x="470" y="38" text-anchor="middle" fill="#cba6f7" font-size="12" font-weight="bold">Fiber E (x + fst d)</text>

    <!-- Lifted parallel transport arrow upstairs -->
    <path d="M 176 96 Q 320 74, 462 88" fill="none" stroke="#a6e3a1" stroke-width="2.5" marker-end="url(#arrGreen12b)"/>
    <text x="320" y="72" text-anchor="middle" fill="#a6e3a1" font-size="12" font-weight="bold">∇ x d : E x → E (x + fst d)</text>

    <circle cx="170" cy="96" r="4.5" fill="#f9e2af"/>
    <text x="128" y="100" text-anchor="middle" fill="#f9e2af" font-size="12" font-weight="bold">u : E x</text>

    <circle cx="470" cy="88" r="4.5" fill="#f9e2af"/>
    <text x="536" y="92" text-anchor="middle" fill="#f9e2af" font-size="11.5" font-weight="bold">∇ x d u</text>

    <!-- Base line R downstairs -->
    <line x1="90" y1="184" x2="550" y2="184" stroke="#2a3346" stroke-width="2"/>
    <text x="56" y="188" text-anchor="middle" fill="#8c96b2" font-size="12">Base R</text>

    <line x1="176" y1="184" x2="462" y2="184" stroke="#89dceb" stroke-width="2.5" marker-end="url(#arrCyan12b)"/>
    <text x="320" y="174" text-anchor="middle" fill="#89dceb" font-size="12" font-weight="bold">infinitesimal step d : D</text>

    <circle cx="170" cy="184" r="4.5" fill="#f9e2af"/>
    <text x="170" y="206" text-anchor="middle" fill="#f9e2af" font-size="12" font-weight="bold">x</text>

    <circle cx="470" cy="184" r="4.5" fill="#f9e2af"/>
    <text x="470" y="206" text-anchor="middle" fill="#f9e2af" font-size="12" font-weight="bold">x + fst d</text>
  </svg>
</div>

Suppose `E : R → Type` is a bundle of fibers over the base line `R`. A **connection** `∇` on `E` tells us how to **parallel-transport** a fiber element `u : E x` along an infinitesimal step `d : D` from `x` to `x + fst d`, subject to the identity law that stepping by `0D` leaves `u` unchanged:
$$\nabla : (x : R) (d : D) \to E\, x \to E\, (x + \text{fst}\; d)$$

```agda
module Geometry (L : SmoothRing) where
  open SmoothRing L

  record Connection (E : R → Type) : Type where
    field
      ∇ : (x : R) (d : D) → E x → E (x + fst d)
      ∇-id : (x : R) (u : E x)
           → PathP (λ i → E (0R-right x i)) (∇ x 0D u) u

  open Connection public
```

## 2. Infinitesimal Holonomy and Curvature (`curv`)

<div align="center" style="margin: 1.5rem 0;">
  <svg width="460" height="200" viewBox="0 0 460 200" xmlns="http://www.w3.org/2000/svg" style="background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <defs>
      <marker id="arrCyan12" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#89dceb"/>
      </marker>
      <marker id="arrLav12" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#cba6f7"/>
      </marker>
      <marker id="arrPink12" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#f38ba8"/>
      </marker>
    </defs>

    <!-- Route 1: East (d₁) then North (d₂) -->
    <line x1="120" y1="150" x2="312" y2="150" stroke="#89dceb" stroke-width="2.3" marker-end="url(#arrCyan12)"/>
    <text x="195" y="170" fill="#89dceb" font-size="12">∇ x d₁</text>

    <line x1="320" y1="150" x2="320" y2="62" stroke="#89dceb" stroke-width="2.3" marker-end="url(#arrCyan12)"/>
    <text x="330" y="108" fill="#89dceb" font-size="12">∇ (x + d₁) d₂</text>

    <!-- Route 2: North (d₂) then East (d₁) -->
    <line x1="120" y1="150" x2="120" y2="58" stroke="#cba6f7" stroke-width="2.3" marker-end="url(#arrLav12)"/>
    <text x="48" y="108" fill="#cba6f7" font-size="12">∇ x d₂</text>

    <line x1="120" y1="50" x2="296" y2="50" stroke="#cba6f7" stroke-width="2.3" marker-end="url(#arrLav12)"/>
    <text x="165" y="36" fill="#cba6f7" font-size="12">∇ (x + d₂) d₁</text>

    <!-- Curvature discrepancy arrow -->
    <line x1="320" y1="56" x2="306" y2="50" stroke="#f38ba8" stroke-width="2.3" marker-end="url(#arrPink12)"/>
    <text x="332" y="48" fill="#f38ba8" font-size="12" font-weight="bold">Curv ∇</text>

    <circle cx="120" cy="150" r="4.5" fill="#f9e2af"/>
    <text x="95" y="168" fill="#f9e2af" font-size="12" font-weight="bold">u : E x</text>
  </svg>
</div>

What happens when we transport a fiber element `u : E x` around an **infinitesimal parallelogram** spanned by two infinitesimal directions `d₁ d₂ : D`?
1. **Path 1 (East then North):** First transport `u` along `d₁` to `x + d₁`, then transport along `d₂` to `(x + d₁) + d₂`.
2. **Path 2 (North then East):** First transport `u` along `d₂` to `x + d₂`, then transport along `d₁` to `(x + d₂) + d₁`.

In differential geometry, the **curvature** `curv` of `∇` at `(x, d₁, d₂, u)` is a dependent path comparing these two routes around the infinitesimal square! When `curv` vanishes (`refl` on trivial bundles), the connection is **flat** (just like the universal cover of $S^1$ in Lecture 11).

```agda
  record ShiftLaws : Type where
    field
      shiftComm : (x a b : R) → (x + a) + b ≡ (x + b) + a

  open ShiftLaws

  -- Curvature 2-form type of a connection ∇ along infinitesimal square (d₁, d₂)
  Curv : {E : R → Type} (S : ShiftLaws) (C : Connection E)
       → (x : R) (d₁ d₂ : D) (u : E x) → Type
  Curv {E} S C x d₁ d₂ u =
    PathP (λ i → E (shiftComm S x (fst d₁) (fst d₂) i))
          (∇ C (x + fst d₁) d₂ (∇ C x d₁ u))
          (∇ C (x + fst d₂) d₁ (∇ C x d₂ u))
```

## 3. Exercises & Solutions

### Exercise 12.1: Constant Tangent Vector (`zeroVec`)
For any space `M` and point `m : M`, construct the zero tangent vector `zeroVec m : T M` whose basepoint `basePt (zeroVec m)` reduces definitionally to `m`.

```agda
  zeroVec : {M : Type} → M → T M
  zeroVec m = λ _ → m

  basePtZeroVec : {M : Type} (m : M) → basePt (zeroVec m) ≡ m
  basePtZeroVec m = refl
```

### Exercise 12.2: Pushing Tangent Vectors Forward (`dMap`)
Given any function `f : M → N`, define its differential (pushforward) `dMap f : T M → T N` and prove that it commutes with `basePt` definitionally.

```agda
  dMap : {M N : Type} → (M → N) → T M → T N
  dMap f v = λ d → f (v d)

  dMapBasePt : {M N : Type} (f : M → N) (v : T M)
             → basePt (dMap f v) ≡ f (basePt v)
  dMapBasePt f v = refl
```

### Exercise 12.3: Flatness of the Trivial Bundle (`trivialConn`)
On a constant (trivial) bundle `E = λ _ → F`, define the trivial connection `trivialConn` that keeps every fiber element `u : F` constant, and prove that it satisfies `∇-id` by `refl`.

```agda
  trivialConn : (F : Type) → Connection (λ _ → F)
  ∇ (trivialConn F) x d u  = u
  ∇-id (trivialConn F) x u = refl
```

---

[← Lecture 11](Lecture11) • [Mini-Lectures Index](./)
