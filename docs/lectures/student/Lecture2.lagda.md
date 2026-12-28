# Mini-Lecture 2: Propositions as Types, Negation & Implication

```agda
{-# OPTIONS --cubical --guardedness #-}

module Lecture2 where

open import Cubical.Foundations.Prelude
open import Cubical.Data.Prod
open import Cubical.Data.Sum
open import Cubical.Data.Empty renaming (⊥ to Empty; rec to exfalso)
open import Cubical.Data.Unit
```

## 0. Propositions as Types

```agda
andComm : {A B : Type} → A × B → B × A
andComm (a , b) = (b , a)

orIntroL : {A B : Type} → A → A ⊎ B
orIntroL a = inl a
```

## 1. Negation

```agda
¬_ : Type → Type
¬ A = A → Empty

explosion : {B : Type} → Empty → B
explosion ()

nonContradiction : {A : Type} → ¬ (A × (¬ A))
nonContradiction (a , notA) = notA a
```

## 2. Implication

```agda
modusPonens : {A B : Type} → A → (A → B) → B
modusPonens a f = f a

syllogism : {A B C : Type} → (A → B) → (B → C) → (A → C)
syllogism f g a = g (f a)

contrapositive : {A B : Type} → (A → B) → (¬ B → ¬ A)
contrapositive f notB a = notB (f a)
```

## 3. Exercises

### Exercise 2.1: Double Negation Introduction
Prove constructively that any proposition `A` implies `¬ (¬ A)`.

```agda
doubleNeg : {A : Type} → A → ¬ (¬ A)
doubleNeg = {! !}
```

### Exercise 2.2: Triple Negation Collapse
Prove constructively that three negations collapse to one: `¬ (¬ (¬ A)) → ¬ A`.

```agda
tripleNeg : {A : Type} → ¬ (¬ (¬ A)) → ¬ A
tripleNeg = {! !}
```

### Exercise 2.3: Disjunctive Syllogism
Prove that if `A ⊎ B` holds and `¬ A` holds, then `B` must hold.

```agda
disjunctiveSyllogism : {A B : Type} → A ⊎ B → ¬ A → B
disjunctiveSyllogism = {! !}
```
