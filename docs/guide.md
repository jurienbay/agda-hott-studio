---
layout: default
title: Cubical Agda & HoTT Guide
---

<p><a href="./">&larr; Back to Home</a></p>

# Cubical Agda &amp; HoTT Guide

## 1. Paths as Functions out of the Interval

In Homotopy Type Theory, types are spaces, terms `a : A` are points, and equality proofs `p : x ≡ y` are continuous paths parameterized by the abstract interval `i : I` with endpoints `i0` and `i1`.

In Cubical Agda, `p : x ≡ y` is literally a function `p : I → A` where `p i0` reduces definitionally to `x` and `p i1` reduces to `y`:

```agda
{-# OPTIONS --cubical --guardedness #-}
module IntroHoTT where

open import Cubical.Foundations.Prelude

reflPath : {A : Type} (x : A) → x ≡ x
reflPath x = λ i → x

symPath : {A : Type} {x y : A} → x ≡ y → y ≡ x
symPath p = λ i → p (~ i)
```

## 2. Higher Inductive Types (S¹)

Higher Inductive Types define spaces using both point constructors and path constructors. Placing the cursor inside `{! x !}` and pressing `Ctrl+C` case-splits on the circle's constructors (`base` and `loop i`) while showing the exact boundary conditions `⊢ i = i0 → base` and `⊢ i = i1 → base`:

```agda
data S¹ : Type where
  base : S¹
  loop : base ≡ base

doubleLoop : S¹ → S¹
doubleLoop base     = base
doubleLoop (loop i) = (loop ∙ loop) i
```

## 3. Cohesive HoTT &amp; Synthetic Differential Geometry

Using backslash sequences (`\flat` → `♭`, `\sharp` → `♯`, `\bigcirc` → `◯`, `\Sigma` → `Σ`, `\in` → `∈`, `\forall` → `∀`), you can express cohesive modalities and infinitesimal tangent bundles directly:

```agda
postulate
  R : Type
  _+_ _*_ : R → R → R
  0R 1R : R

D : Type
D = Σ[ d ∈ R ] (d * d ≡ 0R)

postulate
  kock-lawvere : (f : D → R) → Σ[ b ∈ R ] (∀ d → f d ≡ f 0R + (b * fst d))

T : Type → Type
T M = D → M
```
