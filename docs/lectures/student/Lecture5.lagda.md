# Mini-Lecture 5: Coproducts & Disjunctions

```agda
{-# OPTIONS --cubical --guardedness #-}

module Lecture5 where

open import Cubical.Foundations.Prelude
open import Cubical.Data.Empty renaming (⊥ to Empty; rec to exfalso)
```

## 0. Coproducts as Disjoint Unions (`A ⊎' B`)

```agda
data _⊎'_ (A B : Type) : Type where
  inl : A → A ⊎' B
  inr : B → A ⊎' B

[_,_] : {A B C : Type} → (A → C) → (B → C) → (A ⊎' B → C)
[ f , g ] (inl a) = f a
[ f , g ] (inr b) = g b
```

## 1. Disjunctions ($A \lor B$)

```agda
orIntroL : {A B : Type} → A → A ⊎' B
orIntroL a = inl a

orIntroR : {A B : Type} → B → A ⊎' B
orIntroR b = inr b

orComm : {A B : Type} → A ⊎' B → B ⊎' A
orComm (inl a) = inr a
orComm (inr b) = inl b
```

## 2. Exercises

### Exercise 5.1: Idempotence of Disjunction
Prove that `A ⊎' A` implies `A`.

```agda
orIdem : {A : Type} → A ⊎' A → A
orIdem = {! !}
```

### Exercise 5.2: Constructive De Morgan's Law (Negated Disjunction)
Prove that refuting a disjunction `¬' (A ⊎' B)` gives a proof of `¬' A` and a proof of `¬' B`.

```agda
¬'_ : Type → Type
¬'_ X = X → Empty

deMorganOrL : {A B : Type} → ¬' (A ⊎' B) → ¬' A
deMorganOrL = {! !}

deMorganOrR : {A B : Type} → ¬' (A ⊎' B) → ¬' B
deMorganOrR = {! !}
```

### Exercise 5.3: Distribution of Conjunction Over Disjunction
Prove that `A × (B ⊎' C)` implies `(A × B) ⊎' (A × C)`.

```agda
open import Cubical.Data.Prod using (_×_; _,_)

andDistOr : {A B C : Type} → A × (B ⊎' C) → (A × B) ⊎' (A × C)
andDistOr = {! !}
```
