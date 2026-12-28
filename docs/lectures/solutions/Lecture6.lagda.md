---
layout: default
title: "Mini-Lecture 6: Σ-Types & Reconstructing the Product Type"
permalink: /lectures/Lecture6/
---

[← Back to Mini-Lectures](./)

# Mini-Lecture 6: Σ-Types & Reconstructing the Product Type

```agda
{-# OPTIONS --cubical --guardedness --safe #-}

module Lecture6 where

open import Cubical.Foundations.Prelude
open import Lecture4 using (_×'_; _,_; fst'; snd')
```

## 0. Demonstration of the Σ-Type (`Σ' A B`)

In Lecture 4, the second coordinate `b : B` of a pair `(a , b) : A ×' B` lived in a fixed type `B`. What if the type of the second coordinate **depends on the value** `a : A` of the first coordinate?

Given a base space `A : Type` and a type family (fibration) `B : A → Type`, the **dependent pair type** (or **$\Sigma$-type**) `Σ' A B` is the space of pairs `(a , b)` where:
* `fst' p : A` is a point in the base space `A`.
* `snd' p : B (fst' p)` is a point living in the **fiber** `B (fst' p)` above `fst' p`!

Geometrically, `Σ' A B` is the **total space** of the fibration `B : A → Type`, assembled by gluing all the fibers `B a` together over `A`.

```agda
record Σ' (A : Type) (B : A → Type) : Type where
  constructor _,_
  field
    fst' : A
    snd' : B fst'

open Σ' public

-- Dependent elimination (induction) for Σ-types:
-- Any section of C : Σ' A B → Type is determined by its values on pairs (a , b).
indΣ : {A : Type} {B : A → Type} {C : Σ' A B → Type}
     → ((a : A) (b : B a) → C (a , b))
     → (p : Σ' A B) → C p
indΣ f (a , b) = f a b
```

## 1. Reconstructing the Product Type from Σ

<div align="center" style="margin: 1.5rem 0;">
  <svg width="640" height="235" viewBox="0 0 640 235" xmlns="http://www.w3.org/2000/svg" style="background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <!-- Left: Ordinary Product Bool × Nat -->
    <text x="155" y="28" text-anchor="middle" fill="#89dceb" font-size="13" font-weight="bold">Product: Bool × Nat</text>
    <text x="155" y="45" text-anchor="middle" fill="#8c96b2" font-size="11">(2nd type is ALWAYS Nat)</text>

    <!-- Column 1: true -->
    <rect x="30" y="60" width="115" height="98" rx="6" fill="rgba(137, 220, 235, 0.10)" stroke="#89dceb" stroke-width="1.8"/>
    <text x="87.5" y="82" text-anchor="middle" fill="#89dceb" font-size="12" font-weight="bold">Nat</text>
    <text x="87.5" y="110" text-anchor="middle" fill="#cdd6f4" font-size="11.5">(true , 0)</text>
    <text x="87.5" y="132" text-anchor="middle" fill="#f9e2af" font-size="11.5" font-weight="bold">(true , 3)</text>

    <!-- Column 2: false -->
    <rect x="165" y="60" width="115" height="98" rx="6" fill="rgba(137, 220, 235, 0.10)" stroke="#89dceb" stroke-width="1.8"/>
    <text x="222.5" y="82" text-anchor="middle" fill="#89dceb" font-size="12" font-weight="bold">Nat</text>
    <text x="222.5" y="110" text-anchor="middle" fill="#cdd6f4" font-size="11.5">(false , 0)</text>
    <text x="222.5" y="132" text-anchor="middle" fill="#cdd6f4" font-size="11.5">(false , 3)</text>

    <!-- Base labels left -->
    <text x="87.5" y="182" text-anchor="middle" fill="#a6e3a1" font-size="12" font-weight="bold">true</text>
    <text x="222.5" y="182" text-anchor="middle" fill="#a6e3a1" font-size="12" font-weight="bold">false</text>
    <text x="155" y="206" text-anchor="middle" fill="#8c96b2" font-size="11">Base: Bool</text>

    <!-- Divider -->
    <line x1="315" y1="22" x2="315" y2="212" stroke="#2a3346" stroke-width="1.5" stroke-dasharray="4 4"/>

    <!-- Right: Dependent Pair Σ Bool B -->
    <text x="475" y="28" text-anchor="middle" fill="#cba6f7" font-size="13" font-weight="bold">Σ-Type: Σ Bool B</text>
    <text x="475" y="45" text-anchor="middle" fill="#8c96b2" font-size="11">(B true = Nat, B false = Bool)</text>

    <!-- Column 1: B true = Nat -->
    <rect x="345" y="60" width="120" height="98" rx="6" fill="rgba(137, 220, 235, 0.10)" stroke="#89dceb" stroke-width="1.8"/>
    <text x="405" y="82" text-anchor="middle" fill="#89dceb" font-size="11.5" font-weight="bold">B true = Nat</text>
    <text x="405" y="110" text-anchor="middle" fill="#cdd6f4" font-size="11.5">(true , 0)</text>
    <text x="405" y="132" text-anchor="middle" fill="#f9e2af" font-size="11.5" font-weight="bold">(true , 3)</text>

    <!-- Column 2: B false = Bool -->
    <rect x="485" y="60" width="125" height="98" rx="6" fill="rgba(203, 166, 247, 0.14)" stroke="#cba6f7" stroke-width="1.8"/>
    <text x="547.5" y="82" text-anchor="middle" fill="#cba6f7" font-size="11.5" font-weight="bold">B false = Bool</text>
    <text x="547.5" y="110" text-anchor="middle" fill="#f9e2af" font-size="11.5" font-weight="bold">(false , true)</text>
    <text x="547.5" y="132" text-anchor="middle" fill="#cdd6f4" font-size="11.5">(false , false)</text>

    <!-- Base labels right -->
    <text x="405" y="182" text-anchor="middle" fill="#a6e3a1" font-size="12" font-weight="bold">true</text>
    <text x="547.5" y="182" text-anchor="middle" fill="#a6e3a1" font-size="12" font-weight="bold">false</text>
    <text x="475" y="206" text-anchor="middle" fill="#8c96b2" font-size="11">Base: Bool</text>
  </svg>
</div>

Notice what happens when the type family `B : A → Type` is **constant** (`λ _ → B`, ignoring its input `a : A`):
* The first projection `fst' p` has type `A`.
* The second projection `snd' p` has type `(λ _ → B) (fst' p)`, which reduces definitionally to `B`!

Therefore, **the ordinary Cartesian product `A × B` is not a separate primitive—it is just the degenerate case of a $\Sigma$-type over a constant family!**

```agda
-- Reconstructing the binary product type purely from Σ'
_×''_ : Type → Type → Type
A ×'' B = Σ' A (λ _ → B)

-- Reconstructing pairing and projections
pair'' : {A B : Type} → A → B → A ×'' B
pair'' a b = (a , b)

proj1'' : {A B : Type} → A ×'' B → A
proj1'' p = fst' p

proj2'' : {A B : Type} → A ×'' B → B
proj2'' p = snd' p
```

## 2. Exercises & Solutions

### Exercise 6.1: Equivalence Between `A ×' B` and `A ×'' B`
Prove that our primitive product `A ×' B` from Lecture 4 and our Σ-reconstructed product `A ×'' B` have inverse translations whose round-trips hold definitionally (`refl`).

```agda
toΣProd : {A B : Type} → A ×' B → A ×'' B
toΣProd (a , b) = (a , b)

fromΣProd : {A B : Type} → A ×'' B → A ×' B
fromΣProd (a , b) = (a , b)

roundTrip1 : {A B : Type} (p : A ×' B) → fromΣProd (toΣProd p) ≡ p
roundTrip1 p = refl

roundTrip2 : {A B : Type} (p : A ×'' B) → toΣProd (fromΣProd p) ≡ p
roundTrip2 p = refl
```

### Exercise 6.2: Dependent Currying (`curryΣ`)
Generalize `curry'` from Lecture 4 to dependent pairs: convert a dependent function `(p : Σ' A B) → C p` into `(a : A) (b : B a) → C (a , b)`.

```agda
curryΣ : {A : Type} {B : A → Type} {C : Σ' A B → Type}
       → ((p : Σ' A B) → C p)
       → ((a : A) (b : B a) → C (a , b))
curryΣ f a b = f (a , b)
```

### Exercise 6.3: Associativity of Σ-Types
Show that a nested dependent pair `Σ' (Σ' A B) (λ p → C (fst' p) (snd' p))` can be re-associated into `Σ' A (λ a → Σ' (B a) (λ b → C a b))`.

```agda
assocΣ : {A : Type} {B : A → Type} {C : (a : A) → B a → Type}
       → Σ' (Σ' A B) (λ p → C (fst' p) (snd' p))
       → Σ' A (λ a → Σ' (B a) (λ b → C a b))
assocΣ ((a , b) , c) = (a , (b , c))
```

---

[← Lecture 5](Lecture5) • [Lecture 7 →](Lecture7)
