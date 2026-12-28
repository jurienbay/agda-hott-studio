# Mini-Lecture 10: Contractibility, Equivalences & Univalence

```agda
{-# OPTIONS --cubical --guardedness #-}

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

```agda
isContrUnit' : isContr Unit
isContrUnit' = tt , λ { tt → refl }
```

## 1. Equivalences (`A ≃ B`)

```agda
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

```agda
notPath : Bool ≡ Bool
notPath = ua notEquiv'
```

## 3. Exercises

### Exercise 10.1: Computing Transport Along Univalence
Use `uaβ` to prove that transporting `true` along `notPath` computes to `false`.

```agda
transportNotTrue : transport notPath true ≡ false
transportNotTrue = {! !}
```

### Exercise 10.2: Commutativity of Products via Univalence
Construct a swap isomorphism between `A × B` and `B × A`, promote it to an equivalence `A × B ≃ B × A`, and turn it into a path `A × B ≡ B × A`.

```agda
swap' : {A B : Type} → A × B → B × A
swap' (a , b) = (b , a)

swap'K : {A B : Type} (p : B × A) → swap' (swap' p) ≡ p
swap'K = {! !}

×-comm-equiv : {A B : Type} → (A × B) ≃ (B × A)
×-comm-equiv = {! !}

×-comm-path : {A B : Type} → (A × B) ≡ (B × A)
×-comm-path = {! !}
```

### Exercise 10.3: Symmetry of Type Equivalences
Prove that if `A ≃ B`, then `B ≃ A`.

```agda
symEquiv : {A B : Type} → A ≃ B → B ≃ A
symEquiv = {! !}
```
