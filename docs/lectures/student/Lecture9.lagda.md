# Mini-Lecture 9: Higher Inductive Types, Transport & Dependent Paths

```agda
{-# OPTIONS --cubical --guardedness #-}

module Lecture9 where

open import Cubical.Foundations.Prelude
open import Cubical.Foundations.GroupoidLaws
```

## 0. Higher Inductive Types (HITs): The Interval & The Circle

```agda
data Interval : Type where
  zero : Interval
  one  : Interval
  seg  : zero ≡ one

data S¹ : Type where
  base : S¹
  loop : base ≡ base

recS¹ : {A : Type} (b : A) (l : b ≡ b) → S¹ → A
recS¹ b l base     = b
recS¹ b l (loop i) = l i
```

## 1. Fibrations and Transport Along Paths

```agda
substRefl' : {A : Type} (P : A → Type) {x : A} (u : P x)
           → subst P refl u ≡ u
substRefl' P u = substRefl {B = P} u

double : S¹ → S¹
double = recS¹ base (loop ∙ loop)
```

## 2. Dependent Paths (`PathP`) and Circle Induction

```agda
elimS¹ : {P : S¹ → Type}
       → (b : P base)
       → (l : PathP (λ i → P (loop i)) b b)
       → (x : S¹) → P x
elimS¹ b l base     = b
elimS¹ b l (loop i) = l i
```

## 3. Exercises

### Exercise 9.1: Contractibility of the Interval HIT
Prove that every point `x : Interval` is connected by a path to `zero`.

```agda
contractInterval : (x : Interval) → zero ≡ x
contractInterval = {! !}
```

### Exercise 9.2: Functoriality of Transport Along Path Composition
Prove that transporting along `p ∙ q` agrees with transporting along `p` and then along `q`.

```agda
substComp : {A : Type} (P : A → Type) {x y z : A} (p : x ≡ y) (q : y ≡ z) (u : P x)
          → subst P (p ∙ q) u ≡ subst P q (subst P p u)
substComp = {! !}
```

### Exercise 9.3: Circle Induction (`idS¹ x ≡ x`)
Define `idS¹ : S¹ → S¹` using `recS¹` and prove by induction on `S¹` that `idS¹ x ≡ x` for all `x : S¹`.

```agda
idS¹ : S¹ → S¹
idS¹ = recS¹ base loop

idS¹-is-id : (x : S¹) → idS¹ x ≡ x
idS¹-is-id = {! !}
```

### Exercise 9.4: Circle Group Multiplication (`mult : S¹ → S¹ → S¹`)
Thinking of $S^1$ as the complex unit circle $U(1)$, use `recS¹`, `funExt`, and the 1-turn rotation homotopy `rot` to define circle multiplication `mult : S¹ → S¹ → S¹`.

```agda
substLoop : {A : Type} {x y : A} (p : x ≡ y) (q : x ≡ x)
          → subst (λ z → z ≡ z) p q ≡ (sym p ∙ q) ∙ p
substLoop {x = x} p q =
  J (λ y' p' → subst (λ z → z ≡ z) p' q ≡ (sym p' ∙ q) ∙ p')
    (substRefl {B = λ z → z ≡ z} {x = x} q ∙ lUnit q ∙ rUnit (sym refl ∙ q))
    p

rot : (x : S¹) → x ≡ x
rot base     = loop
rot (loop i) =
  toPathP {A = λ j → loop j ≡ loop j} (substLoop loop loop ∙ cong (_∙ loop) (lCancel loop) ∙ sym (lUnit loop)) i

mult : S¹ → S¹ → S¹
mult = {! !}
```
