---
layout: default
title: "Mini-Lecture 4: Products & Conjunctions"
permalink: /lectures/Lecture4/
---

[← Back to Mini-Lectures](./)

# Mini-Lecture 4: Products & Conjunctions

```agda
{-# OPTIONS --cubical --guardedness --safe #-}

module Lecture4 where

open import Cubical.Foundations.Prelude
```

## 0. Products as Spaces (`A ×' B`)

Given two types `A` and `B`, how do we form the space of **ordered pairs** `(a , b)` where `a : A` and `b : B`?
We define the **Cartesian product type** `A ×' B` by its formation, introduction, and elimination rules:
* **Introduction (Pairing):** Given `a : A` and `b : B`, we form `(a , b) : A ×' B`.
* **Elimination (Projections):** Given a pair `p : A ×' B`, we extract its first coordinate `fst' p : A` and second coordinate `snd' p : B`.

<div align="center" style="margin: 1.5rem 0;">
  <svg width="640" height="245" viewBox="0 0 640 245" xmlns="http://www.w3.org/2000/svg" style="max-width: 100%; height: auto; background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <defs>
      <marker id="arrCyan4" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#89dceb"/>
      </marker>
      <marker id="arrLav4" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#cba6f7"/>
      </marker>
      <marker id="arrGreen4" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#a6e3a1"/>
      </marker>
    </defs>

    <!-- Left inputs: Bool and Nat -->
    <rect x="28" y="34" width="115" height="72" rx="6" fill="rgba(137, 220, 235, 0.10)" stroke="#89dceb" stroke-width="1.8"/>
    <text x="85.5" y="55" text-anchor="middle" fill="#89dceb" font-size="12" font-weight="bold">Bool</text>
    <text x="85.5" y="78" text-anchor="middle" fill="#f9e2af" font-size="11.5" font-weight="bold">true</text>
    <text x="85.5" y="96" text-anchor="middle" fill="#cdd6f4" font-size="11.5">false</text>

    <rect x="28" y="132" width="115" height="72" rx="6" fill="rgba(203, 166, 247, 0.12)" stroke="#cba6f7" stroke-width="1.8"/>
    <text x="85.5" y="153" text-anchor="middle" fill="#cba6f7" font-size="12" font-weight="bold">Nat</text>
    <text x="85.5" y="176" text-anchor="middle" fill="#cdd6f4" font-size="11.5">0, 1, 2...</text>
    <text x="85.5" y="194" text-anchor="middle" fill="#f9e2af" font-size="11.5" font-weight="bold">3</text>

    <!-- Pairing constructor arrow (_,_) -->
    <path d="M 148 70 Q 195 70, 215 110" fill="none" stroke="#a6e3a1" stroke-width="2" marker-end="url(#arrGreen4)"/>
    <path d="M 148 168 Q 195 168, 215 128" fill="none" stroke="#a6e3a1" stroke-width="2" marker-end="url(#arrGreen4)"/>
    <text x="182" y="123" text-anchor="middle" fill="#a6e3a1" font-size="12" font-weight="bold">_,_</text>

    <!-- Center: Cartesian Grid Bool ×' Nat -->
    <rect x="225" y="24" width="250" height="196" rx="10" fill="rgba(166, 227, 161, 0.05)" stroke="#2a3346" stroke-width="1.8"/>
    <text x="350" y="46" text-anchor="middle" fill="#a6e3a1" font-size="13" font-weight="bold">Product: Bool ×' Nat</text>

    <!-- 2x2 grid of pairs -->
    <rect x="242" y="60" width="102" height="58" rx="5" fill="rgba(137, 220, 235, 0.08)" stroke="#2a3346" stroke-width="1.4"/>
    <text x="293" y="93" text-anchor="middle" fill="#cdd6f4" font-size="11.5">(true , 0)</text>

    <rect x="356" y="60" width="102" height="58" rx="5" fill="rgba(137, 220, 235, 0.08)" stroke="#2a3346" stroke-width="1.4"/>
    <text x="407" y="93" text-anchor="middle" fill="#cdd6f4" font-size="11.5">(false , 0)</text>

    <rect x="242" y="128" width="102" height="58" rx="5" fill="rgba(249, 226, 175, 0.14)" stroke="#f9e2af" stroke-width="1.8"/>
    <text x="293" y="161" text-anchor="middle" fill="#f9e2af" font-size="11.5" font-weight="bold">(true , 3)</text>

    <rect x="356" y="128" width="102" height="58" rx="5" fill="rgba(137, 220, 235, 0.08)" stroke="#2a3346" stroke-width="1.4"/>
    <text x="407" y="161" text-anchor="middle" fill="#cdd6f4" font-size="11.5">(false , 3)</text>

    <text x="350" y="207" text-anchor="middle" fill="#8c96b2" font-size="11">Requires BOTH coordinates</text>

    <!-- Right: Projections fst' and snd' -->
    <line x1="482" y1="88" x2="545" y2="70" stroke="#89dceb" stroke-width="2" marker-end="url(#arrCyan4)"/>
    <text x="512" y="68" text-anchor="middle" fill="#89dceb" font-size="11.5" font-weight="bold">fst'</text>
    <text x="582" y="72" text-anchor="middle" fill="#f9e2af" font-size="12" font-weight="bold">true</text>

    <line x1="482" y1="156" x2="545" y2="174" stroke="#cba6f7" stroke-width="2" marker-end="url(#arrLav4)"/>
    <text x="512" y="182" text-anchor="middle" fill="#cba6f7" font-size="11.5" font-weight="bold">snd'</text>
    <text x="582" y="178" text-anchor="middle" fill="#f9e2af" font-size="12" font-weight="bold">3</text>
  </svg>
</div>

In Cubical Agda, defining a product as a `record` gives us **definitional $\eta$-equality**: every pair `p : A ×' B` is definitionally equal to `(fst' p , snd' p)`!

```agda
record _×'_ (A B : Type) : Type where
  constructor _,_
  field
    fst' : A
    snd' : B

open _×'_ public

-- Universal property of products:
-- A map into A ×' B is uniquely determined by a pair of maps into A and B.
⟨_,_⟩ : {C A B : Type} → (C → A) → (C → B) → (C → A ×' B)
⟨ f , g ⟩ c = (f c , g c)

-- Definitional η-law for products holds by `refl`
prodEta : {A B : Type} (p : A ×' B) → (fst' p , snd' p) ≡ p
prodEta p = refl
```

## 1. Conjunctions ($A \land B$)

Under **Propositions-as-Types** (Lecture 2), when `A` and `B` are logical propositions, the product type `A ×' B` **is** the logical conjunction **$A \land B$** ("`A` and `B`"):
* To **prove** $A \land B$, you must provide *both* a proof `a : A` and a proof `b : B` via `(a , b)`.
* To **use** a proof `p : A ×' B`, you project out `fst' p : A` ($\land$-elimination left) or `snd' p : B` ($\land$-elimination right).

```agda
-- Conjunction introduction
andIntro : {A B : Type} → A → B → A ×' B
andIntro a b = (a , b)

-- Conjunction elimination (left and right)
andElimL : {A B : Type} → A ×' B → A
andElimL p = fst' p

andElimR : {A B : Type} → A ×' B → B
andElimR p = snd' p
```

## 2. Exercises & Solutions

### Exercise 4.1: Associativity of Conjunction
Prove that `(A ×' B) ×' C` implies `A ×' (B ×' C)`.

```agda
andAssoc : {A B C : Type} → (A ×' B) ×' C → A ×' (B ×' C)
andAssoc ((a , b) , c) = (a , (b , c))
```

### Exercise 4.2: Currying and Uncurrying
Show that a function taking a conjunction `(A ×' B) → C` is equivalent to a curried implication `A → B → C`.

```agda
curry' : {A B C : Type} → (A ×' B → C) → (A → B → C)
curry' f a b = f (a , b)

uncurry' : {A B C : Type} → (A → B → C) → (A ×' B → C)
uncurry' f (a , b) = f a b
```

### Exercise 4.3: Distributivity of Implication Over Conjunction
Prove that `(C → A ×' B)` implies `(C → A) ×' (C → B)`.

```agda
impDistAnd : {A B C : Type} → (C → A ×' B) → (C → A) ×' (C → B)
impDistAnd f = (λ c → fst' (f c)) , (λ c → snd' (f c))
```

---

[← Lecture 3](Lecture3) • [Lecture 5 →](Lecture5)
