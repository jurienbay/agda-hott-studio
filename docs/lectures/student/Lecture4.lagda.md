# Mini-Lecture 4: Products & Conjunctions

```agda
{-# OPTIONS --cubical --guardedness #-}

module Lecture4 where

open import Cubical.Foundations.Prelude
```

## 0. Products as Spaces (`A ×' B`)

```agda
record _×'_ (A B : Type) : Type where
  constructor _,_
  field
    fst' : A
    snd' : B

open _×'_ public

⟨_,_⟩ : {C A B : Type} → (C → A) → (C → B) → (C → A ×' B)
⟨ f , g ⟩ c = (f c , g c)

prodEta : {A B : Type} (p : A ×' B) → (fst' p , snd' p) ≡ p
prodEta p = refl
```

## 1. Conjunctions ($A \land B$)

```agda
andIntro : {A B : Type} → A → B → A ×' B
andIntro a b = (a , b)

andElimL : {A B : Type} → A ×' B → A
andElimL p = fst' p

andElimR : {A B : Type} → A ×' B → B
andElimR p = snd' p
```

## 2. Exercises

### Exercise 4.1: Associativity of Conjunction
Prove that `(A ×' B) ×' C` implies `A ×' (B ×' C)`.

```agda
andAssoc : {A B C : Type} → (A ×' B) ×' C → A ×' (B ×' C)
andAssoc = {! !}
```

### Exercise 4.2: Currying and Uncurrying
Show that a function taking a conjunction `(A ×' B) → C` is equivalent to a curried implication `A → B → C`.

```agda
curry' : {A B C : Type} → (A ×' B → C) → (A → B → C)
curry' = {! !}

uncurry' : {A B C : Type} → (A → B → C) → (A ×' B → C)
uncurry' = {! !}
```

### Exercise 4.3: Distributivity of Implication Over Conjunction
Prove that `(C → A ×' B)` implies `(C → A) ×' (C → B)`.

```agda
impDistAnd : {A B C : Type} → (C → A ×' B) → (C → A) ×' (C → B)
impDistAnd = {! !}
```
