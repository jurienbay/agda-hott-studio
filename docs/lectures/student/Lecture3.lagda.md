# Mini-Lecture 3: Applying Dependent Functions to Propositions

```agda
{-# OPTIONS --cubical --guardedness #-}

module Lecture3 where

open import Cubical.Foundations.Prelude
open import Cubical.Data.Sigma
```

## 0. Predicates as Type Families

```agda
ConnectedTo : {A : Type} → A → A → Type
ConnectedTo x₀ x = x₀ ≡ x
```

## 1. Universal Quantification as Dependent Functions ($\Pi$-Types)

```agda
univInst : {A : Type} {P : A → Type} → ((x : A) → P x) → (a : A) → P a
univInst f a = f a

allRefl : {A : Type} → (x : A) → ConnectedTo x x
allRefl x = refl
```

## 2. Applying Dependent Functions to Paths (`apd`)

```agda
apd : {A : Type} {P : A → Type} (f : (x : A) → P x) {x y : A} (p : x ≡ y)
    → PathP (λ i → P (p i)) (f x) (f y)
apd f p = λ i → f (p i)
```

## 3. Existential Quantification as Dependent Pairs ($\Sigma$-Types)

```agda
existsConnected : {A : Type} (x : A) → Σ A (ConnectedTo x)
existsConnected x = x , refl
```

## 4. Exercises

### Exercise 3.1: Fiberwise Implication (Forall Distribution)
Prove that if `(x : A) → (P x → Q x)` holds and `(x : A) → P x` holds, then `(x : A) → Q x` holds.

```agda
forallMP : {A : Type} {P Q : A → Type}
         → ((x : A) → P x → Q x)
         → ((x : A) → P x)
         → ((x : A) → Q x)
forallMP = {! !}
```

### Exercise 3.2: From Universal to Existential (on Inhabited Spaces)
Prove that if a space `A` has at least one point `a : A`, then a universal proof `(x : A) → P x` yields an existential proof `Σ A P`.

```agda
forallToExists : {A : Type} {P : A → Type} → A → ((x : A) → P x) → Σ A P
forallToExists = {! !}
```

### Exercise 3.3: Transporting a Proposition Along a Path
Using `subst`, prove that if `P x` holds and there is a path `p : x ≡ y`, then `P y` holds as well.

```agda
leibniz : {A : Type} (P : A → Type) {x y : A} → x ≡ y → P x → P y
leibniz = {! !}
```
