# Mini-Lecture 6: Σ-Types & Reconstructing the Product Type

```agda
{-# OPTIONS --cubical --guardedness #-}

module Lecture6 where

open import Cubical.Foundations.Prelude
open import Cubical.Data.Prod using (_×_; _,_)
```

## 0. Demonstration of the Σ-Type (`Σ' A B`)

```agda
record Σ' (A : Type) (B : A → Type) : Type where
  constructor _,_
  field
    fst' : A
    snd' : B fst'

open Σ' public

indΣ : {A : Type} {B : A → Type} {C : Σ' A B → Type}
     → ((a : A) (b : B a) → C (a , b))
     → (p : Σ' A B) → C p
indΣ f (a , b) = f a b
```

## 1. Reconstructing the Product Type from Σ

```agda
_×'_ : Type → Type → Type
A ×' B = Σ' A (λ _ → B)

pair'' : {A B : Type} → A → B → A ×' B
pair'' a b = (a , b)

proj1'' : {A B : Type} → A ×' B → A
proj1'' p = fst' p

proj2'' : {A B : Type} → A ×' B → B
proj2'' p = snd' p
```

## 2. Exercises

### Exercise 6.1: Equivalence Between `A × B` and `A ×' B`
Prove that `A × B` and `A ×' B` have inverse translations whose round-trips hold definitionally (`refl`).

```agda
toΣProd : {A B : Type} → A × B → A ×' B
toΣProd = {! !}

fromΣProd : {A B : Type} → A ×' B → A × B
fromΣProd = {! !}

roundTrip1 : {A B : Type} (p : A × B) → fromΣProd (toΣProd p) ≡ p
roundTrip1 = {! !}

roundTrip2 : {A B : Type} (p : A ×' B) → toΣProd (fromΣProd p) ≡ p
roundTrip2 = {! !}
```

### Exercise 6.2: Dependent Currying (`curryΣ`)
Convert a dependent function `(p : Σ' A B) → C p` into `(a : A) (b : B a) → C (a , b)`.

```agda
curryΣ : {A : Type} {B : A → Type} {C : Σ' A B → Type}
       → ((p : Σ' A B) → C p)
       → ((a : A) (b : B a) → C (a , b))
curryΣ = {! !}
```

### Exercise 6.3: Associativity of Σ-Types
Re-associate `Σ' (Σ' A B) (λ p → C (fst' p) (snd' p))` into `Σ' A (λ a → Σ' (B a) (λ b → C a b))`.

```agda
assocΣ : {A : Type} {B : A → Type} {C : (a : A) → B a → Type}
       → Σ' (Σ' A B) (λ p → C (fst' p) (snd' p))
       → Σ' A (λ a → Σ' (B a) (λ b → C a b))
assocΣ = {! !}
```
