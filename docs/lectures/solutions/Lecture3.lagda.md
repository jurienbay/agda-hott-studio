---
layout: default
title: "Mini-Lecture 3: Applying Dependent Functions to Propositions"
permalink: /lectures/Lecture3/
---

[← Back to Mini-Lectures](./)

# Mini-Lecture 3: Applying Dependent Functions to Propositions

```agda
{-# OPTIONS --cubical --guardedness --safe #-}

module Lecture3 where

open import Cubical.Foundations.Prelude
open import Cubical.Data.Sigma
```

## 0. Predicates as Type Families

In Lecture 2, propositions were standalone types `P : Type`. To make statements **about** the points `x : A` of a space, we use a **type family** (or **predicate**):
$$P : A \to \text{Type}$$

<div align="center" style="margin: 1.5rem 0;">
  <svg width="460" height="225" viewBox="0 0 460 225" xmlns="http://www.w3.org/2000/svg" style="background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <defs>
      <marker id="arrDown3" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#8c96b2"/>
      </marker>
    </defs>

    <!-- Total Space label -->
    <text x="18" y="24" fill="#8c96b2" font-size="12">Total Space (Σ A P)</text>

    <!-- Vertical fibers P x₁, P x₂, P x₃ -->
    <line x1="120" y1="36" x2="120" y2="142" stroke="#cba6f7" stroke-width="2.2"/>
    <text x="106" y="28" fill="#cba6f7" font-size="12" font-weight="bold">P x₁</text>

    <line x1="230" y1="36" x2="230" y2="142" stroke="#cba6f7" stroke-width="2.2"/>
    <text x="216" y="28" fill="#cba6f7" font-size="12" font-weight="bold">P x₂</text>

    <line x1="340" y1="36" x2="340" y2="142" stroke="#cba6f7" stroke-width="2.2"/>
    <text x="326" y="28" fill="#cba6f7" font-size="12" font-weight="bold">P x₃</text>

    <!-- Section curve f : (x : A) → P x picking one point per fiber -->
    <path d="M 85 95 Q 175 55, 230 78 T 375 68" fill="none" stroke="#a6e3a1" stroke-width="2.4"/>
    <text x="262" y="54" fill="#a6e3a1" font-size="12" font-weight="bold">section f : (x : A) → P x</text>

    <!-- Points f x₁, f x₂, f x₃ inside each fiber -->
    <circle cx="120" cy="83" r="4.5" fill="#f9e2af"/>
    <text x="84" y="79" fill="#f9e2af" font-size="11" font-weight="bold">f x₁</text>

    <circle cx="230" cy="78" r="4.5" fill="#f9e2af"/>
    <text x="194" y="74" fill="#f9e2af" font-size="11" font-weight="bold">f x₂</text>

    <circle cx="340" cy="82" r="4.5" fill="#f9e2af"/>
    <text x="348" y="86" fill="#f9e2af" font-size="11" font-weight="bold">f x₃</text>

    <!-- Projection arrow from total space to base space -->
    <line x1="415" y1="75" x2="415" y2="155" stroke="#8c96b2" stroke-width="1.6" stroke-dasharray="3 3" marker-end="url(#arrDown3)"/>
    <text x="422" y="118" fill="#8c96b2" font-size="11">fst</text>

    <!-- Base space A -->
    <line x1="65" y1="182" x2="395" y2="182" stroke="#89dceb" stroke-width="2.6"/>
    <text x="18" y="186" fill="#89dceb" font-size="12" font-weight="bold">Base A</text>

    <!-- Base points x₁, x₂, x₃ -->
    <circle cx="120" cy="182" r="4.5" fill="#f9e2af"/>
    <text x="112" y="204" fill="#f9e2af" font-size="12" font-weight="bold">x₁</text>

    <circle cx="230" cy="182" r="4.5" fill="#f9e2af"/>
    <text x="222" y="204" fill="#f9e2af" font-size="12" font-weight="bold">x₂</text>

    <circle cx="340" cy="182" r="4.5" fill="#f9e2af"/>
    <text x="332" y="204" fill="#f9e2af" font-size="12" font-weight="bold">x₃</text>
  </svg>
</div>

For each point `x : A`, `P x` is the **fiber** over `x`—the proposition asserting that property $P$ holds at $x$.

```agda
-- Example: Given a space A and a fixed basepoint x₀ : A,
-- "being connected by a path to x₀" is a predicate P : A → Type.
ConnectedTo : {A : Type} → A → A → Type
ConnectedTo x₀ x = x₀ ≡ x
```

## 1. Universal Quantification as Dependent Functions ($\Pi$-Types)

How do we assert that predicate `P : A → Type` holds **for every** `x : A` ($\forall x : A.\, P(x)$)?
We form the **dependent function type** ($\Pi$-type):
$$(x : A) \to P\, x$$

A term `f : (x : A) → P x` is a function that takes *any* point `x : A` and returns a proof `f x : P x` in the exact fiber over `x`.
* Geometrically, `f` is a **section** of the fibration `P : A → Type`.
* Logically, applying `f` to a specific point `a : A` is **Universal Instantiation** ($\forall$-elimination).

```agda
-- Universal instantiation: if P holds for all x : A, it holds at any specific a : A
univInst : {A : Type} {P : A → Type} → ((x : A) → P x) → (a : A) → P a
univInst f a = f a

-- Example: Every point x : A is connected to itself
allRefl : {A : Type} → (x : A) → ConnectedTo x x
allRefl x = refl
```

## 2. Applying Dependent Functions to Paths (`apd`)

<div align="center" style="margin: 1.5rem 0;">
  <svg width="460" height="220" viewBox="0 0 460 220" xmlns="http://www.w3.org/2000/svg" style="background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <defs>
      <marker id="arrCyan3" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#89dceb"/>
      </marker>
      <marker id="arrGreen3" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#a6e3a1"/>
      </marker>
    </defs>

    <!-- Fibers P x and P y -->
    <line x1="110" y1="30" x2="110" y2="140" stroke="#cba6f7" stroke-width="2" stroke-dasharray="4 3"/>
    <text x="95" y="22" fill="#cba6f7" font-size="13" font-weight="bold">P x</text>

    <line x1="350" y1="30" x2="350" y2="140" stroke="#cba6f7" stroke-width="2" stroke-dasharray="4 3"/>
    <text x="335" y="22" fill="#cba6f7" font-size="13" font-weight="bold">P y</text>

    <!-- Dependent path apd f p upstairs -->
    <path d="M 110 85 C 180 45, 280 55, 350 95" fill="none" stroke="#a6e3a1" stroke-width="2.5" marker-mid="url(#arrGreen3)"/>
    <text x="155" y="52" fill="#a6e3a1" font-size="12" font-weight="bold">apd f p : PathP (λ i → P (p i)) (f x) (f y)</text>

    <circle cx="110" cy="85" r="4.5" fill="#f9e2af"/>
    <text x="72" y="89" fill="#f9e2af" font-size="12" font-weight="bold">f x</text>

    <circle cx="350" cy="95" r="4.5" fill="#f9e2af"/>
    <text x="362" y="99" fill="#f9e2af" font-size="12" font-weight="bold">f y</text>

    <!-- Base space A and path p downstairs -->
    <line x1="60" y1="180" x2="400" y2="180" stroke="#2a3346" stroke-width="2"/>
    <text x="20" y="184" fill="#8c96b2" font-size="12">Base A</text>

    <path d="M 110 180 L 342 180" stroke="#89dceb" stroke-width="2.5" marker-end="url(#arrCyan3)"/>
    <text x="205" y="202" fill="#89dceb" font-size="13" font-weight="bold">p : x ≡ y</text>

    <circle cx="110" cy="180" r="4.5" fill="#f9e2af"/>
    <text x="106" y="202" fill="#f9e2af" font-size="13" font-weight="bold">x</text>

    <circle cx="350" cy="180" r="4.5" fill="#f9e2af"/>
    <text x="346" y="202" fill="#f9e2af" font-size="13" font-weight="bold">y</text>
  </svg>
</div>

Here is where **Paths** (Lecture 1) and **Dependent Propositions** (Lecture 2–3) unify:

Suppose we have a proof `f : (x : A) → P x` that predicate `P` holds everywhere on `A`, and we have a path `p : x ≡ y` connecting two points in `A`. What happens when we apply `f` to the path `p`?
* `f x` lives in the fiber `P x`.
* `f y` lives in the fiber `P y`.
* Because `P x` and `P y` are *different* types, `f x ≡ f y` wouldn't even type-check! Instead, `λ i → f (p i)` produces a **dependent path** (`PathP`) lying directly over `p`:
  $$\text{apd}\; f\; p : \text{PathP}\; (\lambda i \to P (p\, i))\; (f\, x)\; (f\, y)$$

```agda
-- Dependent action on paths (apd): applying a dependent proof f to a path p
apd : {A : Type} {P : A → Type} (f : (x : A) → P x) {x y : A} (p : x ≡ y)
    → PathP (λ i → P (p i)) (f x) (f y)
apd f p = λ i → f (p i)
```

## 3. Existential Quantification as Dependent Pairs ($\Sigma$-Types)

To assert that **there exists** some `x : A` such that `P x` holds ($\exists x : A.\, P(x)$), we pair a witness `a : A` with a proof `pa : P a` inside a **$\Sigma$-type** `Σ A P`:

```agda
-- Every point x : A has at least one point connected to it (namely itself)
existsConnected : {A : Type} (x : A) → Σ A (ConnectedTo x)
existsConnected x = x , refl
```

## 4. Exercises & Solutions

### Exercise 3.1: Fiberwise Implication (Forall Distribution)
Prove that if `(x : A) → (P x → Q x)` holds and `(x : A) → P x` holds, then `(x : A) → Q x` holds.

```agda
forallMP : {A : Type} {P Q : A → Type}
         → ((x : A) → P x → Q x)
         → ((x : A) → P x)
         → ((x : A) → Q x)
forallMP imp pf x = imp x (pf x)
```

### Exercise 3.2: From Universal to Existential (on Inhabited Spaces)
Prove that if a space `A` has at least one point `a : A`, then a universal proof `(x : A) → P x` yields an existential proof `Σ A P`.

```agda
forallToExists : {A : Type} {P : A → Type} → A → ((x : A) → P x) → Σ A P
forallToExists a f = a , f a
```

### Exercise 3.3: Transporting a Proposition Along a Path
Using `subst`, prove that if `P x` holds and there is a path `p : x ≡ y`, then `P y` holds as well (indiscernibility of identicals / Leibniz's law).

```agda
leibniz : {A : Type} (P : A → Type) {x y : A} → x ≡ y → P x → P y
leibniz P p px = subst P p px
```

---

[← Lecture 2](Lecture2) • [Lecture 4 →](Lecture4)
