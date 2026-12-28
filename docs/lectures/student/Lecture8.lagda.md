# Mini-Lecture 8: Inductive Types, Natural Numbers & Path Algebra

```agda
{-# OPTIONS --cubical --guardedness #-}

module Lecture8 where

open import Cubical.Foundations.Prelude
```

## 0. Inductive Types as Freely Generated Spaces

```agda
data ℕ' : Type where
  zero : ℕ'
  suc  : ℕ' → ℕ'

_+_ : ℕ' → ℕ' → ℕ'
zero  + m = m
suc n + m = suc (n + m)
```

## 1. Induction as Dependent Recursion

```agda
indℕ : {P : ℕ' → Type}
     → P zero
     → ((n : ℕ') → P n → P (suc n))
     → (n : ℕ') → P n
indℕ z s zero    = z
indℕ z s (suc n) = s n (indℕ z s n)
```

## 2. Definitional vs. Propositional Equality

```agda
+-zeroL : (n : ℕ') → zero + n ≡ n
+-zeroL n = refl

+-zeroR : (n : ℕ') → n + zero ≡ n
+-zeroR zero    = refl
+-zeroR (suc n) = cong suc (+-zeroR n)
```

## 3. Exercises

### Exercise 8.1: Successor on the Right
Prove by induction on `n` that `n + suc m ≡ suc (n + m)`.

```agda
+-sucR : (n m : ℕ') → n + suc m ≡ suc (n + m)
+-sucR = {! !}
```

### Exercise 8.2: Associativity of Addition
Use induction on `x` and `cong suc` to build a path `(x + y) + z ≡ x + (y + z)`.

```agda
+-assoc : (x y z : ℕ') → (x + y) + z ≡ x + (y + z)
+-assoc = {! !}
```

### Exercise 8.3: Commutativity of Addition
Combine `+-zeroR` and `+-sucR` with path composition `_∙_` and `sym` to prove `n + m ≡ m + n`.

```agda
+-comm : (n m : ℕ') → n + m ≡ m + n
+-comm = {! !}
```
