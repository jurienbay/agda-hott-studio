---
layout: default
title: "Mini-Lecture 7: Demonstration of the Existential Quantifier"
permalink: /lectures/Lecture7/
---

[← Back to Mini-Lectures](./)

# Mini-Lecture 7: Demonstration of the Existential Quantifier

```agda
{-# OPTIONS --cubical --guardedness --safe #-}

module Lecture7 where

open import Cubical.Foundations.Prelude
open import Cubical.Data.Empty renaming (⊥ to Empty)
open import Lecture4 using (_×'_)
import Lecture4 as Prod
open import Lecture6 using (Σ'; _,_; fst'; snd')
```

## 0. Existential Quantification as a Σ-Type ($\exists x : A.\, P(x)$)

Just as universal quantification $\forall x : A.\, P(x)$ is the dependent function type `(x : A) → P x` (Lecture 3), **constructive existential quantification** $\exists x : A.\, P(x)$ ("there exists an `x` in `A` such that `P x` holds") is the **dependent pair type**:
$$\exists x : A.\, P(x) :\equiv \Sigma'\; A\; P$$

<div align="center" style="margin: 1.5rem 0;">
  <svg width="640" height="235" viewBox="0 0 640 235" xmlns="http://www.w3.org/2000/svg" style="max-width: 100%; height: auto; background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <defs>
      <marker id="arrCyan7" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#89dceb"/>
      </marker>
      <marker id="arrLav7" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#cba6f7"/>
      </marker>
    </defs>

    <!-- Title -->
    <text x="320" y="26" text-anchor="middle" fill="#a6e3a1" font-size="13" font-weight="bold">Constructive Existential: ∃' Nat IsEven  ≡  Σ' Nat IsEven</text>

    <!-- Left: Fibers over Nat showing empty vs inhabited fibers -->
    <rect x="30" y="44" width="320" height="166" rx="8" fill="rgba(203, 166, 247, 0.06)" stroke="#2a3346" stroke-width="1.6"/>
    <text x="190" y="65" text-anchor="middle" fill="#8c96b2" font-size="11.5">Predicate Fibers (IsEven n : Type)</text>

    <!-- Fiber over 2 (inhabited) -->
    <rect x="48" y="78" width="84" height="82" rx="5" fill="rgba(137, 220, 235, 0.08)" stroke="#89dceb" stroke-width="1.4"/>
    <text x="90" y="97" text-anchor="middle" fill="#89dceb" font-size="11" font-weight="bold">IsEven 2</text>
    <text x="90" y="124" text-anchor="middle" fill="#cdd6f4" font-size="11">pf₂</text>
    <text x="90" y="182" text-anchor="middle" fill="#a6e3a1" font-size="12" font-weight="bold">2</text>

    <!-- Fiber over 3 (empty ⊥) -->
    <rect x="148" y="78" width="84" height="82" rx="5" fill="rgba(243, 139, 168, 0.08)" stroke="#f38ba8" stroke-width="1.4" stroke-dasharray="3 3"/>
    <text x="190" y="97" text-anchor="middle" fill="#f38ba8" font-size="11" font-weight="bold">IsEven 3</text>
    <text x="190" y="124" text-anchor="middle" fill="#f38ba8" font-size="11">(empty ⊥)</text>
    <text x="190" y="182" text-anchor="middle" fill="#8c96b2" font-size="12">3</text>

    <!-- Fiber over 4 (chosen witness!) -->
    <rect x="248" y="78" width="84" height="82" rx="5" fill="rgba(249, 226, 175, 0.14)" stroke="#f9e2af" stroke-width="1.8"/>
    <text x="290" y="97" text-anchor="middle" fill="#f9e2af" font-size="11" font-weight="bold">IsEven 4</text>
    <circle cx="290" cy="122" r="4.5" fill="#f9e2af"/>
    <text x="290" y="142" text-anchor="middle" fill="#f9e2af" font-size="11" font-weight="bold">pf₄</text>
    <text x="290" y="182" text-anchor="middle" fill="#f9e2af" font-size="12" font-weight="bold">4</text>

    <text x="190" y="201" text-anchor="middle" fill="#8c96b2" font-size="10.5">Base Type: Nat</text>

    <!-- Arrow packaging witness + certificate -->
    <line x1="358" y1="126" x2="412" y2="126" stroke="#a6e3a1" stroke-width="2.2" marker-end="url(#arrCyan7)"/>
    <text x="385" y="114" text-anchor="middle" fill="#a6e3a1" font-size="11" font-weight="bold">pair</text>

    <!-- Right: Resulting Existential Witness Pair -->
    <rect x="422" y="56" width="190" height="142" rx="8" fill="rgba(249, 226, 175, 0.08)" stroke="#f9e2af" stroke-width="1.8"/>
    <text x="517" y="79" text-anchor="middle" fill="#f9e2af" font-size="12" font-weight="bold">Proof Term: (4 , pf₄)</text>

    <line x1="438" y1="92" x2="596" y2="92" stroke="#2a3346" stroke-width="1.2"/>

    <text x="517" y="116" text-anchor="middle" fill="#89dceb" font-size="11.5" font-weight="bold">fst' = 4 : Nat</text>
    <text x="517" y="133" text-anchor="middle" fill="#8c96b2" font-size="10.5">(explicit witness)</text>

    <text x="517" y="160" text-anchor="middle" fill="#cba6f7" font-size="11.5" font-weight="bold">snd' = pf₄ : IsEven 4</text>
    <text x="517" y="177" text-anchor="middle" fill="#8c96b2" font-size="10.5">(proof certificate)</text>
  </svg>
</div>

Why? In constructive type theory, you cannot claim that an object with property `P` exists merely by showing that its non-existence leads to a contradiction. Instead, a proof `w : Σ' A P` **must exhibit an explicit witness**:
* `fst' w : A` is the **witness** element.
* `snd' w : P (fst' w)` is the **proof certificate** that this specific witness satisfies `P`.

```agda
-- Syntax alias for existential quantification
∃' : (A : Type) (P : A → Type) → Type
∃' A P = Σ' A P

-- Existential introduction: supply a witness `a : A` and a proof `pa : P a`
existsIntro : {A : Type} {P : A → Type} (a : A) → P a → ∃' A P
existsIntro a pa = (a , pa)

-- Existential elimination: if knowing `a : A` and `pa : P a` lets you prove `C`
-- (where `C` does not depend on `a`), then `∃' A P` implies `C`.
existsElim : {A : Type} {P : A → Type} {C : Type}
           → ∃' A P → ((a : A) → P a → C) → C
existsElim (a , pa) use = use a pa
```

## 1. Quantifier Dualities and Logical Laws

Because $\forall$ is a $\Pi$-type and $\exists$ is a $\Sigma$-type, classical quantifier laws become transparent higher-order functions:
* **De Morgan for Quantifiers:** Refuting an existential statement $\neg (\exists x : A.\, P(x))$ is logically equivalent to proving a universal negation $\forall x : A.\, \neg P(x)$.
* **Currying with Existentials:** Proving $(\exists x : A.\, P(x)) \to C$ is the exact same thing as proving $\forall x : A.\, (P(x) \to C)$.

```agda
¬'_ : Type → Type
¬'_ X = X → Empty

-- ¬ (∃ x : A, P x)  →  ∀ x : A, ¬ (P x)
notExistsToForallNot : {A : Type} {P : A → Type}
                     → ¬' (∃' A P) → ((x : A) → ¬' (P x))
notExistsToForallNot notEx x px = notEx (x , px)

-- (∀ x : A, ¬ (P x))  →  ¬ (∃ x : A, P x)
forallNotToNotExists : {A : Type} {P : A → Type}
                     → ((x : A) → ¬' (P x)) → ¬' (∃' A P)
forallNotToNotExists allNot (x , px) = allNot x px
```

## 2. Exercises & Solutions

### Exercise 7.1: Existential Monotonicity (Mapping Under `∃'`)
Prove that if `P x → Q x` holds for every `x : A`, then `∃' A P` implies `∃' A Q`.

```agda
existsMap : {A : Type} {P Q : A → Type}
          → ((x : A) → P x → Q x)
          → ∃' A P → ∃' A Q
existsMap f (x , px) = (x , f x px)
```

### Exercise 7.2: Distributing `∃'` Over Conjunction (`∃ x, (P x ×' Q x)`)
Prove that if there exists an `x : A` satisfying both `P x` and `Q x`, then there exists an `x : A` satisfying `P x` and there exists an `x : A` satisfying `Q x`. *(Why does the converse fail in general?)*

```agda
existsAndSplit : {A : Type} {P Q : A → Type}
               → ∃' A (λ x → P x ×' Q x)
               → (∃' A P) ×' (∃' A Q)
existsAndSplit (x , p) = (x , Prod.fst' p) Prod., (x , Prod.snd' p)
```

### Exercise 7.3: Frobenius Reciprocity
Prove the constructive equivalence between `Q ×' (∃' A P)` and `∃' A (λ x → Q ×' P x)` when `Q : Type` does not depend on `x : A`.

```agda
frobeniusTo : {A : Type} {P : A → Type} {Q : Type}
            → Q ×' (∃' A P) → ∃' A (λ x → Q ×' P x)
frobeniusTo p = (fst' (Prod.snd' p) , (Prod.fst' p Prod., snd' (Prod.snd' p)))

frobeniusFrom : {A : Type} {P : A → Type} {Q : Type}
              → ∃' A (λ x → Q ×' P x) → Q ×' (∃' A P)
frobeniusFrom (x , p) = (Prod.fst' p Prod., (x , Prod.snd' p))
```

---

[← Lecture 6](Lecture6) • [Lecture 8 →](Lecture8)
