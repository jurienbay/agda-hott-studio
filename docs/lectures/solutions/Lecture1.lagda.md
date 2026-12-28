---
layout: default
title: "Mini-Lecture 1: Types, Terms, Paths & Paths of Paths"
permalink: /lectures/Lecture1/
---

[← Back to Mini-Lectures](./)

# Mini-Lecture 1: Types, Terms, Paths & Paths of Paths

```agda
{-# OPTIONS --cubical --guardedness --safe #-}

module Lecture1 where

open import Cubical.Foundations.Prelude
open import Cubical.Foundations.GroupoidLaws
```

## 0. Types and Terms

In traditional set-theoretic foundations, you first assume a universe of bare elements and then carve out sets using membership ($x \in S$). **Homotopy Type Theory (HoTT)** flips this perspective:
* A **type** `A : Type` is a primitive mathematical space (like a point, a line segment, a circle, or a sphere).
* A **term** `a : A` is a **point** living inside that space. You never ask whether $a \in B$ for an unrelated type $B$—every term carries its type intrinsically.

```agda
-- An abstract space A with two points x and y
data Space : Type where
  x : Space
  y : Space

-- Maps between types are continuous functions between spaces
idMap : {X : Type} → X → X
idMap a = a
```

## 1. Paths

In classical logic, equality $x = y$ is a mere truth value (either true or false). In HoTT, an equality proof `p : x ≡ y` is a **continuous path** inside the space `A` starting at point `x` and ending at point `y`.

In **Cubical Agda**, this geometric metaphor is literal:
* There is a built-in abstract interval `I` with two endpoints `i0 : I` and `i1 : I`.
* A path `p : x ≡ y` is literally a function `p : I → A` satisfying `p i0 ≡ x` and `p i1 ≡ y` definitionally.

```agda
-- 1. Reflexivity: the constant path that stays at x for all i : I
reflPath : {X : Type} (a : X) → a ≡ a
reflPath a = λ i → a

-- 2. Symmetry: walk along p backwards using interval reversal (~ i)
symPath : {X : Type} {a b : X} → a ≡ b → b ≡ a
symPath p = λ i → p (~ i)

-- 3. Congruence (ap): a function f : X → Y maps paths in X to paths in Y
congPath : {X Y : Type} (f : X → Y) {a b : X} → a ≡ b → f a ≡ f b
congPath f p = λ i → f (p i)

-- 4. Path concatenation (transitivity): glue p : a ≡ b and q : b ≡ c
compPath : {X : Type} {a b c : X} → a ≡ b → b ≡ c → a ≡ c
compPath p q = p ∙ q
```

## 2. Paths of Paths (2-Paths and Homotopies)

<div align="center" style="margin: 1.5rem 0;">
  <svg width="460" height="190" viewBox="0 0 460 190" xmlns="http://www.w3.org/2000/svg" style="background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <defs>
      <linearGradient id="homotopySheet" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0%" stop-color="#89dceb" stop-opacity="0.22"/>
        <stop offset="100%" stop-color="#cba6f7" stop-opacity="0.22"/>
      </linearGradient>
      <marker id="arrowCyan" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#89dceb"/>
      </marker>
      <marker id="arrowLav" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#cba6f7"/>
      </marker>
      <marker id="arrowGreen" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#a6e3a1"/>
      </marker>
    </defs>

    <!-- Space boundary label -->
    <text x="18" y="26" fill="#8c96b2" font-size="12">Space X</text>

    <!-- Shaded 2-path homotopy sheet α : p ≡ q -->
    <path d="M 80 100 C 160 30, 300 30, 380 100 C 300 165, 160 165, 80 100 Z" fill="url(#homotopySheet)"/>

    <!-- Top path p : x ≡ y -->
    <path d="M 80 100 C 160 30, 300 30, 380 100" fill="none" stroke="#89dceb" stroke-width="2.5" marker-mid="url(#arrowCyan)"/>
    <text x="215" y="38" fill="#89dceb" font-size="13" font-weight="bold">p : x ≡ y</text>

    <!-- Bottom path q : x ≡ y -->
    <path d="M 80 100 C 160 165, 300 165, 380 100" fill="none" stroke="#cba6f7" stroke-width="2.5"/>
    <text x="215" y="168" fill="#cba6f7" font-size="13" font-weight="bold">q : x ≡ y</text>

    <!-- 2-path deformation arrow α : p ≡ q -->
    <line x1="230" y1="56" x2="230" y2="136" stroke="#a6e3a1" stroke-width="1.8" stroke-dasharray="4 3" marker-end="url(#arrowGreen)"/>
    <text x="240" y="102" fill="#a6e3a1" font-size="13" font-weight="bold">α : p ≡ q</text>

    <!-- Endpoints x and y -->
    <circle cx="80" cy="100" r="5" fill="#f9e2af"/>
    <text x="56" y="104" fill="#f9e2af" font-size="14" font-weight="bold">x</text>

    <circle cx="380" cy="100" r="5" fill="#f9e2af"/>
    <text x="394" y="104" fill="#f9e2af" font-size="14" font-weight="bold">y</text>
  </svg>
</div>

Because `x ≡ y` is itself a type (the **path space** between `x` and `y`), two parallel paths `p q : x ≡ y` are simply two points in the space `x ≡ y`. Therefore, we can form **paths between paths**:
$$\alpha : p \equiv q$$

Geometrically, a 2-path $\alpha : p \equiv q$ is a **homotopy**—a continuous 2-dimensional sheet (parameterized by two interval variables `i j : I`) deforming path `p` into path `q` while keeping the endpoints `x` and `y` fixed!

```agda
-- Reversing a path twice yields the exact same path definitionally in Cubical Agda!
symSymDef : {X : Type} {a b : X} (p : a ≡ b) → symPath (symPath p) ≡ p
symSymDef p = refl

-- A genuine 2-path (homotopy): composing p with refl is homotopic to p
rightUnit2Path : {X : Type} {a b : X} (p : a ≡ b) → (p ∙ refl) ≡ p
rightUnit2Path p = sym (rUnit p)

-- Left unit 2-path: composing refl with p is homotopic to p
leftUnit2Path : {X : Type} {a b : X} (p : a ≡ b) → (refl ∙ p) ≡ p
leftUnit2Path p = sym (lUnit p)
```

## 3. Exercises & Solutions

### Exercise 1.1: Whiskering a 2-Path on the Left
Suppose we have a path `p : a ≡ b` and two parallel paths `q r : b ≡ c` connected by a 2-path `α : q ≡ r`. Construct the 2-path `p ∙ q ≡ p ∙ r` by whiskering `α` on the left with `p`.

```agda
whiskerL : {X : Type} {a b c : X} (p : a ≡ b) {q r : b ≡ c} → q ≡ r → (p ∙ q) ≡ (p ∙ r)
whiskerL p α = λ j → p ∙ (α j)
```

### Exercise 1.2: Inverse Cancellation 2-Path
Prove that walking along `p : a ≡ b` and then walking back along `symPath p` is homotopic to the constant path `refl` at `a`.

```agda
cancelRight : {X : Type} {a b : X} (p : a ≡ b) → (p ∙ symPath p) ≡ refl
cancelRight p = rCancel p
```

### Exercise 1.3: Functoriality of `congPath` on 2-Paths
Show that applying a function `f : X → Y` to a 2-path `α : p ≡ q` produces a 2-path `congPath f p ≡ congPath f q` in `Y`.

```agda
cong2Path : {X Y : Type} (f : X → Y) {a b : X} {p q : a ≡ b}
          → p ≡ q → congPath f p ≡ congPath f q
cong2Path f α = λ j i → f (α j i)
```

---

[← Mini-Lectures](./) • [Lecture 2 →](Lecture2)
