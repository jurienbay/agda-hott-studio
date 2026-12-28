# Mini-Lecture 7: Demonstration of the Existential Quantifier

```agda
{-# OPTIONS --cubical --guardedness #-}

module Lecture7 where

open import Cubical.Foundations.Prelude
open import Cubical.Data.Empty renaming (⊥ to Empty)
open import Cubical.Data.Prod using (_×_)
import Cubical.Data.Prod as Prod

record Σ' (A : Type) (B : A → Type) : Type where
  constructor _,_
  field
    fst' : A
    snd' : B fst'

open Σ' public
```

## 0. Existential Quantification as a Σ-Type ($\exists x : A.\, P(x)$)

```agda
∃' : (A : Type) (P : A → Type) → Type
∃' A P = Σ' A P

existsIntro : {A : Type} {P : A → Type} (a : A) → P a → ∃' A P
existsIntro a pa = (a , pa)

existsElim : {A : Type} {P : A → Type} {C : Type}
           → ∃' A P → ((a : A) → P a → C) → C
existsElim (a , pa) use = use a pa
```

## 1. Quantifier Dualities and Logical Laws

```agda
¬'_ : Type → Type
¬'_ X = X → Empty

notExistsToForallNot : {A : Type} {P : A → Type}
                     → ¬' (∃' A P) → ((x : A) → ¬' (P x))
notExistsToForallNot notEx x px = notEx (x , px)

forallNotToNotExists : {A : Type} {P : A → Type}
                     → ((x : A) → ¬' (P x)) → ¬' (∃' A P)
forallNotToNotExists allNot (x , px) = allNot x px
```

## 2. Exercises

### Exercise 7.1: Existential Monotonicity (Mapping Under `∃'`)
Prove that if `P x → Q x` holds for every `x : A`, then `∃' A P` implies `∃' A Q`.

```agda
existsMap : {A : Type} {P Q : A → Type}
          → ((x : A) → P x → Q x)
          → ∃' A P → ∃' A Q
existsMap = {! !}
```

### Exercise 7.2: Distributing `∃'` Over Conjunction (`∃ x, (P x × Q x)`)
Prove that `∃' A (λ x → P x × Q x)` implies `(∃' A P) × (∃' A Q)`.

```agda
existsAndSplit : {A : Type} {P Q : A → Type}
               → ∃' A (λ x → P x × Q x)
               → (∃' A P) × (∃' A Q)
existsAndSplit = {! !}
```

### Exercise 7.3: Frobenius Reciprocity
Prove both directions of the equivalence between `Q × (∃' A P)` and `∃' A (λ x → Q × P x)` when `Q : Type` does not depend on `x : A`.

```agda
frobeniusTo : {A : Type} {P : A → Type} {Q : Type}
            → Q × (∃' A P) → ∃' A (λ x → Q × P x)
frobeniusTo = {! !}

frobeniusFrom : {A : Type} {P : A → Type} {Q : Type}
              → ∃' A (λ x → Q × P x) → Q × (∃' A P)
frobeniusFrom = {! !}
```
