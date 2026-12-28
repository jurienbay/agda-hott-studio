---
layout: default
title: "Mini-Lecture 10: Contractibility, Equivalences & Univalence"
permalink: /lectures/Lecture10/
---

[← Back to Mini-Lectures](./)

# Mini-Lecture 10: Contractibility, Equivalences & Univalence

```agda
{-# OPTIONS --cubical --guardedness --safe #-}

module Lecture10 where

open import Cubical.Foundations.Prelude
open import Cubical.Foundations.Equiv
open import Cubical.Foundations.Isomorphism
open import Cubical.Foundations.Univalence
open import Cubical.Data.Unit
open import Cubical.Data.Bool
open import Cubical.Data.Prod
```

## 0. Contractible Spaces and Homotopy Fibers

In HoTT, we classify spaces by their **homotopy level** (truncation level). At the very bottom sits the notion of a **contractible space** (`isContr A`):
* A type `A` is contractible if it has a center of contraction `c : A` together with a continuous contraction `(x : A) → c ≡ x` pulling every point into `c`.
* Geometrically, a contractible space is homotopy equivalent to a single point.

Given any map `f : A → B` and a target point `y : B`, the **homotopy fiber** `fiber f y` is the space of points `x : A` paired with a path `f x ≡ y` (`Σ[ x ∈ A ] (f x ≡ y)`).

```agda
-- The unit type `Unit` is contractible with center `tt`
isContrUnit' : isContr Unit
isContrUnit' = tt , λ { tt → refl }
```

## 1. Equivalences (`A ≃ B`)

When are two spaces `A` and `B` "the same" up to homotopy? A map `f : A → B` is an **equivalence** (`isEquiv f`) if every homotopy fiber `fiber f y` is contractible—meaning every point in `B` has a unique preimage in `A` up to coherent homotopy.

In practice, the easiest way to build an equivalence `A ≃ B` in Cubical Agda is to provide a map `f : A → B`, an inverse `g : B → A`, and two homotopies `sec : ∀ b → f (g b) ≡ b` and `ret : ∀ a → g (f a) ≡ a`, then promote them via `isoToEquiv`.

```agda
-- Boolean negation is self-inverse, giving a non-trivial self-equivalence `Bool ≃ Bool`
notBool : Bool → Bool
notBool true  = false
notBool false = true

notBoolK : (b : Bool) → notBool (notBool b) ≡ b
notBoolK true  = refl
notBoolK false = refl

notEquiv' : Bool ≃ Bool
notEquiv' = isoToEquiv (iso notBool notBool notBoolK notBoolK)
```

## 2. The Univalence Theorem

Voevodsky's **Univalence Axiom** states that **equivalent types are identical**: the canonical map `pathToEquiv : (A ≡ B) → (A ≃ B)` is itself an equivalence, with inverse:
$$\text{ua} : (A \simeq B) \to (A \equiv B)$$

<div align="center" style="margin: 1.5rem 0;">
  <svg width="640" height="230" viewBox="0 0 640 230" xmlns="http://www.w3.org/2000/svg" style="max-width: 100%; height: auto; background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <defs>
      <marker id="arrCyan10" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#89dceb"/>
      </marker>
      <marker id="arrLav10" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#cba6f7"/>
      </marker>
      <marker id="arrGreen10" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#a6e3a1"/>
      </marker>
    </defs>

    <!-- Left: Equivalence between fibers Bool ≃ Bool -->
    <text x="155" y="28" text-anchor="middle" fill="#89dceb" font-size="13" font-weight="bold">Equivalence: notEquiv' : Bool ≃ Bool</text>

    <!-- Left Bool box -->
    <rect x="45" y="48" width="85" height="90" rx="6" fill="rgba(137, 220, 235, 0.10)" stroke="#89dceb" stroke-width="1.8"/>
    <text x="87.5" y="68" text-anchor="middle" fill="#89dceb" font-size="12" font-weight="bold">Bool</text>
    <text x="87.5" y="96" text-anchor="middle" fill="#f9e2af" font-size="12" font-weight="bold">true</text>
    <text x="87.5" y="122" text-anchor="middle" fill="#cdd6f4" font-size="12">false</text>

    <!-- Right Bool box -->
    <rect x="180" y="48" width="85" height="90" rx="6" fill="rgba(137, 220, 235, 0.10)" stroke="#89dceb" stroke-width="1.8"/>
    <text x="222.5" y="68" text-anchor="middle" fill="#89dceb" font-size="12" font-weight="bold">Bool</text>
    <text x="222.5" y="96" text-anchor="middle" fill="#cdd6f4" font-size="12">true</text>
    <text x="222.5" y="122" text-anchor="middle" fill="#f9e2af" font-size="12" font-weight="bold">false</text>

    <!-- Crossing arrows showing notBool -->
    <line x1="112" y1="93" x2="194" y2="118" stroke="#a6e3a1" stroke-width="2" marker-end="url(#arrGreen10)"/>
    <line x1="112" y1="118" x2="194" y2="93" stroke="#8c96b2" stroke-width="1.5" stroke-dasharray="3 3" marker-end="url(#arrCyan10)"/>

    <text x="155" y="160" text-anchor="middle" fill="#a6e3a1" font-size="11.5" font-weight="bold">transport (ua notEquiv') true = false</text>

    <!-- Center bridge: ua -->
    <line x1="285" y1="95" x2="355" y2="95" stroke="#cba6f7" stroke-width="2.4" marker-end="url(#arrLav10)"/>
    <text x="320" y="83" text-anchor="middle" fill="#cba6f7" font-size="13" font-weight="bold">ua</text>

    <!-- Right: Universe Type with loop notPath : Bool ≡ Bool -->
    <rect x="375" y="40" width="235" height="155" rx="10" fill="rgba(203, 166, 247, 0.08)" stroke="#2a3346" stroke-width="1.8"/>
    <text x="492.5" y="62" text-anchor="middle" fill="#8c96b2" font-size="12" font-weight="bold">Universe: Type</text>

    <!-- Loop path in Type -->
    <path d="M 455 128 C 455 76, 560 76, 560 128 C 560 166, 475 166, 461 135" fill="none" stroke="#cba6f7" stroke-width="2.5" marker-end="url(#arrLav10)"/>
    <text x="515" y="84" text-anchor="middle" fill="#cba6f7" font-size="12" font-weight="bold">notPath : Bool ≡ Bool</text>

    <!-- Point Bool in Type -->
    <circle cx="455" cy="128" r="5.5" fill="#f9e2af"/>
    <text x="425" y="132" text-anchor="middle" fill="#f9e2af" font-size="13" font-weight="bold">Bool</text>
  </svg>
</div>

In Cubical Agda, Univalence is a **proven theorem with computational behavior**: transporting a term `a : A` along `ua e` actually evaluates the underlying function of `e` (`uaβ e a : transport (ua e) a ≡ equivFun e a`)!

```agda
-- `notEquiv'` produces a non-trivial loop `Bool ≡ Bool` in the universe `Type`!
notPath : Bool ≡ Bool
notPath = ua notEquiv'
```

## 3. Exercises & Solutions

### Exercise 10.1: Computing Transport Along Univalence
Use `uaβ` to prove that transporting `true` along `notPath` computes to `false`.

```agda
transportNotTrue : transport notPath true ≡ false
transportNotTrue = uaβ notEquiv' true
```

### Exercise 10.2: Commutativity of Products via Univalence
Construct a swap isomorphism between `A × B` and `B × A`, promote it to an equivalence `A × B ≃ B × A`, and turn it into a path `A × B ≡ B × A` in `Type`.

```agda
swap' : {A B : Type} → A × B → B × A
swap' (a , b) = (b , a)

swap'K : {A B : Type} (p : B × A) → swap' (swap' p) ≡ p
swap'K (b , a) = refl

×-comm-equiv : {A B : Type} → (A × B) ≃ (B × A)
×-comm-equiv = isoToEquiv (iso swap' swap' swap'K swap'K)

×-comm-path : {A B : Type} → (A × B) ≡ (B × A)
×-comm-path = ua ×-comm-equiv
```

### Exercise 10.3: Symmetry of Type Equivalences
Prove that if `A ≃ B`, then `B ≃ A` (hint: `invEquiv` or `ua` + `sym`).

```agda
symEquiv : {A B : Type} → A ≃ B → B ≃ A
symEquiv e = invEquiv e
```

---

[← Lecture 9](Lecture9) • [Lecture 11 →](Lecture11)
