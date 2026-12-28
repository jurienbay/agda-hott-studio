---
layout: default
title: "Mini-Lecture 9: Higher Inductive Types, Transport & Dependent Paths"
permalink: /lectures/Lecture9/
---

[← Back to Mini-Lectures](./)

# Mini-Lecture 9: Higher Inductive Types, Transport & Dependent Paths

```agda
{-# OPTIONS --cubical --guardedness --safe #-}

module Lecture9 where

open import Cubical.Foundations.Prelude
open import Cubical.Foundations.GroupoidLaws
```

## 0. Higher Inductive Types (HITs): The Interval & The Circle

<div align="center" style="margin: 1.5rem 0;">
  <svg width="460" height="170" viewBox="0 0 460 170" xmlns="http://www.w3.org/2000/svg" style="background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <defs>
      <marker id="arrCyan9" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#89dceb"/>
      </marker>
    </defs>

    <!-- Interval HIT on the left -->
    <text x="65" y="28" fill="#8c96b2" font-size="12">Interval HIT</text>
    <line x1="55" y1="90" x2="165" y2="90" stroke="#89dceb" stroke-width="2.5" marker-end="url(#arrCyan9)"/>
    <text x="82" y="76" fill="#89dceb" font-size="12" font-weight="bold">seg : zero ≡ one</text>
    <circle cx="55" cy="90" r="4.5" fill="#f9e2af"/>
    <text x="42" y="112" fill="#f9e2af" font-size="12" font-weight="bold">zero</text>
    <circle cx="172" cy="90" r="4.5" fill="#f9e2af"/>
    <text x="160" y="112" fill="#f9e2af" font-size="12" font-weight="bold">one</text>

    <!-- Circle S¹ HIT on the right -->
    <text x="305" y="28" fill="#8c96b2" font-size="12">Circle HIT (S¹)</text>
    <circle cx="340" cy="90" r="42" fill="none" stroke="#cba6f7" stroke-width="2.5"/>
    <path d="M 340 48 A 42 42 0 0 1 382 90" fill="none" stroke="#89dceb" stroke-width="2.5" marker-end="url(#arrCyan9)"/>
    <text x="388" y="65" fill="#89dceb" font-size="12" font-weight="bold">loop : base ≡ base</text>

    <circle cx="298" cy="90" r="5" fill="#f9e2af"/>
    <text x="255" y="94" fill="#f9e2af" font-size="13" font-weight="bold">base</text>
  </svg>
</div>

Ordinary inductive types (Lecture 8) only have **point constructors**. **Higher Inductive Types (HITs)** generalize this by allowing **path constructors** that glue points together with higher-dimensional paths:
* The **Interval** `Interval` has two endpoints `zero`, `one` and a path `seg : zero ≡ one`.
* The **Circle** `S¹` has a single basepoint `base` and a non-trivial loop `loop : base ≡ base`.

```agda
data Interval : Type where
  zero : Interval
  one  : Interval
  seg  : zero ≡ one

data S¹ : Type where
  base : S¹
  loop : base ≡ base

-- Non-dependent recursion out of S¹:
-- Mapping S¹ into A requires choosing a point b : A and a loop l : b ≡ b.
recS¹ : {A : Type} (b : A) (l : b ≡ b) → S¹ → A
recS¹ b l base     = b
recS¹ b l (loop i) = l i
```

## 1. Fibrations and Transport Along Paths

Given a type family `P : A → Type` (a **fibration** over base space `A`), whenever two base points `x y : A` are connected by a path `p : x ≡ y`, we can lift that path to **transport** points from the fiber `P x` into the fiber `P y`:
$$\text{subst}\; P\; p : P\, x \to P\, y$$

<div align="center" style="margin: 1.5rem 0;">
  <svg width="640" height="245" viewBox="0 0 640 245" xmlns="http://www.w3.org/2000/svg" style="max-width: 100%; height: auto; background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <defs>
      <marker id="arrCyan9c" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#89dceb"/>
      </marker>
      <marker id="arrGreen9c" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#a6e3a1"/>
      </marker>
    </defs>

    <!-- Title -->
    <text x="320" y="25" text-anchor="middle" fill="#cba6f7" font-size="13" font-weight="bold">Concrete Transport: Lifting true Across seg : zero ≡ one</text>

    <!-- Left Fiber: P zero = Bool -->
    <rect x="110" y="44" width="140" height="106" rx="6" fill="rgba(137, 220, 235, 0.10)" stroke="#89dceb" stroke-width="1.8"/>
    <text x="180" y="65" text-anchor="middle" fill="#89dceb" font-size="12" font-weight="bold">P zero = Bool</text>
    <circle cx="180" cy="95" r="4.5" fill="#f9e2af"/>
    <text x="180" y="116" text-anchor="middle" fill="#f9e2af" font-size="11.5" font-weight="bold">true</text>
    <text x="180" y="136" text-anchor="middle" fill="#cdd6f4" font-size="11.5">false</text>

    <!-- Right Fiber: P one = Nat -->
    <rect x="390" y="44" width="140" height="106" rx="6" fill="rgba(203, 166, 247, 0.12)" stroke="#cba6f7" stroke-width="1.8"/>
    <text x="460" y="65" text-anchor="middle" fill="#cba6f7" font-size="12" font-weight="bold">P one = Nat</text>
    <circle cx="460" cy="95" r="4.5" fill="#a6e3a1"/>
    <text x="460" y="116" text-anchor="middle" fill="#a6e3a1" font-size="11.5" font-weight="bold">1 : Nat</text>
    <text x="460" y="136" text-anchor="middle" fill="#cdd6f4" font-size="11.5">0, 2, 3...</text>

    <!-- Horizontal transport arrow upstairs -->
    <line x1="256" y1="95" x2="382" y2="95" stroke="#a6e3a1" stroke-width="2.4" marker-end="url(#arrGreen9c)"/>
    <text x="319" y="83" text-anchor="middle" fill="#a6e3a1" font-size="12" font-weight="bold">subst P seg</text>
    <text x="319" y="113" text-anchor="middle" fill="#8c96b2" font-size="10.5">(converts Bool → Nat)</text>

    <!-- Base Interval downstairs -->
    <line x1="70" y1="188" x2="570" y2="188" stroke="#2a3346" stroke-width="2"/>
    <text x="42" y="192" text-anchor="middle" fill="#8c96b2" font-size="11.5">Base</text>

    <line x1="186" y1="188" x2="452" y2="188" stroke="#89dceb" stroke-width="2.6" marker-end="url(#arrCyan9c)"/>
    <text x="319" y="176" text-anchor="middle" fill="#89dceb" font-size="12" font-weight="bold">seg : zero ≡ one</text>

    <circle cx="180" cy="188" r="4.5" fill="#f9e2af"/>
    <text x="180" y="210" text-anchor="middle" fill="#f9e2af" font-size="12" font-weight="bold">zero</text>

    <circle cx="460" cy="188" r="4.5" fill="#cba6f7"/>
    <text x="460" y="210" text-anchor="middle" fill="#cba6f7" font-size="12" font-weight="bold">one</text>
  </svg>
</div>

```agda
-- Transporting along refl returns a point propositionally equal to the original
substRefl' : {A : Type} (P : A → Type) {x : A} (u : P x)
           → subst P refl u ≡ u
substRefl' P u = substRefl {B = P} u

-- Winding around the circle twice
double : S¹ → S¹
double = recS¹ base (loop ∙ loop)
```

## 2. Dependent Paths (`PathP`) and Circle Induction

To prove a **dependent** theorem `(x : S¹) → P x` about the circle, we cannot supply an ordinary loop `b ≡ b` because `P base` varies as we move around `loop i`. Instead, we supply a **dependent loop** `l : PathP (λ i → P (loop i)) b b` lying over `loop`.

```agda
elimS¹ : {P : S¹ → Type}
       → (b : P base)
       → (l : PathP (λ i → P (loop i)) b b)
       → (x : S¹) → P x
elimS¹ b l base     = b
elimS¹ b l (loop i) = l i
```

## 3. Exercises & Solutions

### Exercise 9.1: Contractibility of the Interval HIT
Prove that every point `x : Interval` is connected by a path to `zero`. Notice how on `seg i`, the interval connection `i ∧ j` traces a square from `refl` (at `i = i0`) to `seg` (at `i = i1`).

```agda
contractInterval : (x : Interval) → zero ≡ x
contractInterval zero    = refl
contractInterval one     = seg
contractInterval (seg i) = λ j → seg (i ∧ j)
```

### Exercise 9.2: Functoriality of Transport Along Path Composition
Prove that transporting along a concatenated path `p ∙ q` agrees with transporting along `p` and then along `q`.

```agda
substComp : {A : Type} (P : A → Type) {x y z : A} (p : x ≡ y) (q : y ≡ z) (u : P x)
          → subst P (p ∙ q) u ≡ subst P q (subst P p u)
substComp P p q u =
  J (λ z' q' → subst P (p ∙ q') u ≡ subst P q' (subst P p u))
    (cong (λ r → subst P r u) (sym (rUnit p)) ∙ sym (substRefl {B = P} (subst P p u)))
    q
```

### Exercise 9.3: Circle Induction (`idS¹ x ≡ x`)
Define `idS¹ : S¹ → S¹` using `recS¹` and prove by induction on `S¹` that `idS¹ x ≡ x` for all `x : S¹`.

```agda
idS¹ : S¹ → S¹
idS¹ = recS¹ base loop

idS¹-is-id : (x : S¹) → idS¹ x ≡ x
idS¹-is-id base     = refl
idS¹-is-id (loop i) = refl
```

### Exercise 9.4: Circle Group Multiplication (`mult : S¹ → S¹ → S¹`)
Thinking of $S^1$ as the complex unit circle $U(1) = \{ z \in \mathbb{C} \mid |z| = 1 \}$, define a 1-turn rotation homotopy `rot : (x : S¹) → x ≡ x` and use `recS¹` to construct circle multiplication `mult : S¹ → S¹ → S¹` so that `mult base` is the identity `λ x → x` and walking around `loop` applies `funExt rot`.

<div align="center" style="margin: 1.5rem 0;">
  <svg width="460" height="190" viewBox="0 0 460 190" xmlns="http://www.w3.org/2000/svg" style="background:#181d28; border:1px solid #2a3346; border-radius:8px; font-family:monospace;">
    <defs>
      <marker id="arrCyan9m" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#89dceb"/>
      </marker>
      <marker id="arrGreen9m" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto">
        <path d="M 0 1 L 10 5 L 0 9 z" fill="#a6e3a1"/>
      </marker>
    </defs>

    <!-- Left circle: input x moving along loop -->
    <text x="58" y="26" fill="#8c96b2" font-size="12">First Circle (x : S¹)</text>
    <circle cx="115" cy="95" r="44" fill="none" stroke="#cba6f7" stroke-width="2.2"/>
    <path d="M 71 95 A 44 44 0 0 1 115 51" fill="none" stroke="#89dceb" stroke-width="2.6" marker-end="url(#arrCyan9m)"/>
    <text x="122" y="45" fill="#89dceb" font-size="11" font-weight="bold">loop i</text>

    <circle cx="71" cy="95" r="4.5" fill="#f9e2af"/>
    <text x="30" y="99" fill="#f9e2af" font-size="12" font-weight="bold">base</text>

    <!-- Mapping arrow between circles -->
    <line x1="185" y1="95" x2="255" y2="95" stroke="#a6e3a1" stroke-width="2" stroke-dasharray="4 3" marker-end="url(#arrGreen9m)"/>
    <text x="195" y="84" fill="#a6e3a1" font-size="12" font-weight="bold">mult x</text>

    <!-- Right circle: y rotated by angle of x -->
    <text x="292" y="26" fill="#8c96b2" font-size="12">Target Circle (S¹)</text>
    <circle cx="345" cy="95" r="44" fill="none" stroke="#cba6f7" stroke-width="2.2"/>
    <path d="M 389 95 A 44 44 0 0 1 345 139" fill="none" stroke="#a6e3a1" stroke-width="2.6" marker-end="url(#arrGreen9m)"/>
    <text x="285" y="156" fill="#a6e3a1" font-size="11" font-weight="bold">rot y (360° turn)</text>

    <circle cx="301" cy="95" r="4.5" fill="#f9e2af"/>
    <text x="260" y="99" fill="#f9e2af" font-size="12" font-weight="bold">base</text>

    <circle cx="389" cy="95" r="4.5" fill="#89dceb"/>
    <text x="398" y="99" fill="#89dceb" font-size="12" font-weight="bold">y</text>
  </svg>
</div>

```agda
-- Transporting a loop q along a path p conjugates q by p
substLoop : {A : Type} {x y : A} (p : x ≡ y) (q : x ≡ x)
          → subst (λ z → z ≡ z) p q ≡ (sym p ∙ q) ∙ p
substLoop {x = x} p q =
  J (λ y' p' → subst (λ z → z ≡ z) p' q ≡ (sym p' ∙ q) ∙ p')
    (substRefl {B = λ z → z ≡ z} {x = x} q ∙ lUnit q ∙ rUnit (sym refl ∙ q))
    p

-- Full 360° rotation homotopy on S¹
rot : (x : S¹) → x ≡ x
rot base     = loop
rot (loop i) =
  toPathP {A = λ j → loop j ≡ loop j} (substLoop loop loop ∙ cong (_∙ loop) (lCancel loop) ∙ sym (lUnit loop)) i

-- Circle group multiplication defined directly via recS¹
mult : S¹ → S¹ → S¹
mult = recS¹ (λ x → x) (funExt rot)
```

---

[← Lecture 8](Lecture8) • [Lecture 10 →](Lecture10)
