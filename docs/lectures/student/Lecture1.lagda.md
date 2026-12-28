# Mini-Lecture 1: Types, Terms, Paths & Paths of Paths

```agda
{-# OPTIONS --cubical --guardedness #-}

module Lecture1 where

open import Cubical.Foundations.Prelude
open import Cubical.Foundations.GroupoidLaws
```

## 0. Types and Terms

```agda
data Space : Type where
  x : Space
  y : Space

idMap : {X : Type} → X → X
idMap a = a
```

## 1. Paths

```agda
reflPath : {X : Type} (a : X) → a ≡ a
reflPath a = λ i → a

symPath : {X : Type} {a b : X} → a ≡ b → b ≡ a
symPath p = λ i → p (~ i)

congPath : {X Y : Type} (f : X → Y) {a b : X} → a ≡ b → f a ≡ f b
congPath f p = λ i → f (p i)

compPath : {X : Type} {a b c : X} → a ≡ b → b ≡ c → a ≡ c
compPath p q = p ∙ q
```

## 2. Paths of Paths (2-Paths and Homotopies)

```agda
symSymDef : {X : Type} {a b : X} (p : a ≡ b) → symPath (symPath p) ≡ p
symSymDef p = refl

rightUnit2Path : {X : Type} {a b : X} (p : a ≡ b) → (p ∙ refl) ≡ p
rightUnit2Path p = sym (rUnit p)

leftUnit2Path : {X : Type} {a b : X} (p : a ≡ b) → (refl ∙ p) ≡ p
leftUnit2Path p = sym (lUnit p)
```

## 3. Exercises

### Exercise 1.1: Whiskering a 2-Path on the Left
Suppose we have a path `p : a ≡ b` and two parallel paths `q r : b ≡ c` connected by a 2-path `α : q ≡ r`. Construct the 2-path `(p ∙ q) ≡ (p ∙ r)` by whiskering `α` on the left with `p`.

```agda
whiskerL : {X : Type} {a b c : X} (p : a ≡ b) {q r : b ≡ c} → q ≡ r → (p ∙ q) ≡ (p ∙ r)
whiskerL = {! !}
```

### Exercise 1.2: Inverse Cancellation 2-Path
Prove that walking along `p : a ≡ b` and then walking back along `symPath p` is homotopic to `refl` at `a`.

```agda
cancelRight : {X : Type} {a b : X} (p : a ≡ b) → (p ∙ symPath p) ≡ refl
cancelRight = {! !}
```

### Exercise 1.3: Functoriality of `congPath` on 2-Paths
Show that applying a function `f : X → Y` to a 2-path `α : p ≡ q` produces a 2-path `congPath f p ≡ congPath f q` in `Y`.

```agda
cong2Path : {X Y : Type} (f : X → Y) {a b : X} {p q : a ≡ b}
          → p ≡ q → congPath f p ≡ congPath f q
cong2Path = {! !}
```
