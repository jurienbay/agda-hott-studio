---
layout: default
title: "Mini-Lecture 2: Propositions as Types, Negation & Implication"
permalink: /lectures/Lecture2/
---

[← Back to Mini-Lectures](./)

# Mini-Lecture 2: Propositions as Types, Negation & Implication

```agda
{-# OPTIONS --cubical --guardedness --safe #-}

module Lecture2 where

open import Cubical.Foundations.Prelude
open import Cubical.Data.Prod
open import Cubical.Data.Sum
open import Cubical.Data.Empty renaming (⊥ to Empty; rec to exfalso)
open import Cubical.Data.Unit
```

## 0. Propositions as Types

Under the **Curry–Howard correspondence** (Propositions-as-Types), logic is not a separate layer sitting on top of mathematics—logical propositions *are* types, and proofs *are* terms inhabiting those types:

| Logical Concept | Type-Theoretic Meaning | How You Prove It |
| :--- | :--- | :--- |
| Proposition $P$ | A type `P : Type` | Construct a term `p : P` |
| Truth ($\top$) | Unit type `Unit` | Supply the single point `tt : Unit` |
| Conjunction ($P \land Q$) | Product type `P × Q` | Supply a pair `(p , q)` |
| Disjunction ($P \lor Q$) | Coproduct type `P ⊎ Q` | Supply `inl p` or `inr q` |

```agda
-- Conjunction is commutative: if we have a point in A × B, we can build one in B × A
andComm : {A B : Type} → A × B → B × A
andComm (a , b) = (b , a)

-- Disjunction introduction: knowing A suffices to prove A ⊎ B
orIntroL : {A B : Type} → A → A ⊎ B
orIntroL a = inl a
```

## 1. Negation

How do we state that a proposition `A` is **false**?
* Falsehood is represented by the **empty type** `Empty` (`⊥`), a space with **zero points** (no constructors).
* **Negation** `¬ A` is defined as a function into the empty type:
  $$\neg A :\equiv (A \to \bot)$$

A term `notA : ¬ A` is a refutation machine: if anyone ever hands you a hypothetical proof `a : A`, `notA a` produces an element of `Empty`—a contradiction.

```agda
¬_ : Type → Type
¬ A = A → Empty

-- Ex Falso Quodlibet (Principle of Explosion):
-- From an element of the empty type, any type B follows vacuously.
explosion : {B : Type} → Empty → B
explosion ()

-- Non-contradiction: A and ¬ A cannot both hold simultaneously
nonContradiction : {A : Type} → ¬ (A × (¬ A))
nonContradiction (a , notA) = notA a
```

## 2. Implication

Logical **implication** $A \implies B$ is the **function type** `A → B`. A proof of $A \implies B$ is a continuous transformation that turns any proof of $A$ into a proof of $B$.

Notice how classical logical tautologies become ordinary higher-order functions:
* **Modus Ponens** is function application.
* **Hypothetical Syllogism** is function composition.
* **Contraposition** reverses an implication by pre-composing with a refutation.

```agda
-- Modus Ponens: from A and (A → B), deduce B
modusPonens : {A B : Type} → A → (A → B) → B
modusPonens a f = f a

-- Hypothetical Syllogism: transitivity of implication
syllogism : {A B C : Type} → (A → B) → (B → C) → (A → C)
syllogism f g a = g (f a)

-- Contrapositive: if A implies B, then ¬ B implies ¬ A
contrapositive : {A B : Type} → (A → B) → (¬ B → ¬ A)
contrapositive f notB a = notB (f a)
```

## 3. Exercises & Solutions

### Exercise 2.1: Double Negation Introduction
Prove constructively that any proposition `A` implies `¬ (¬ A)`. *(Note: The converse `¬ (¬ A) → A` is classical Double Negation Elimination and is not provable in general without excluded middle.)*

```agda
doubleNeg : {A : Type} → A → ¬ (¬ A)
doubleNeg a notA = notA a
```

### Exercise 2.2: Triple Negation Collapse
Even without Double Negation Elimination, prove constructively that three negations collapse to one: `¬ (¬ (¬ A)) → ¬ A`.

```agda
tripleNeg : {A : Type} → ¬ (¬ (¬ A)) → ¬ A
tripleNeg notNotNotA a = notNotNotA (doubleNeg a)
```

### Exercise 2.3: Disjunctive Syllogism
Prove that if `A ⊎ B` holds and `¬ A` holds, then `B` must hold.

```agda
disjunctiveSyllogism : {A B : Type} → A ⊎ B → ¬ A → B
disjunctiveSyllogism (inl a) notA = explosion (notA a)
disjunctiveSyllogism (inr b) notA = b
```

---

[← Lecture 1](Lecture1) • [Lecture 3 →](Lecture3)
