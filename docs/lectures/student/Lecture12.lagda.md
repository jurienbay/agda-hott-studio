# Bonus Mini-Lecture 12: Synthetic Differential Geometry, Connections & Curvature

```agda
{-# OPTIONS --cubical --guardedness #-}

module Lecture12 where

open import Cubical.Foundations.Prelude
open import Cubical.Data.Sigma
```

## 0. Infinitesimal Disks (`D`) and Tangent Bundles (`T M`)

```agda
record SmoothRing : Type₁ where
  field
    R : Type
    0R 1R : R
    _+_ _-_ _·_ : R → R → R
    0R-left  : (x : R) → 0R + x ≡ x
    0R-right : (x : R) → x + 0R ≡ x
    ·-zeroL  : (x : R) → 0R · x ≡ 0R
    ·-zeroR  : (x : R) → x · 0R ≡ 0R

  D : Type
  D = Σ[ d ∈ R ] (d · d ≡ 0R)

  0D : D
  0D = 0R , ·-zeroL 0R

  T : Type → Type
  T M = D → M

  basePt : {M : Type} → T M → M
  basePt v = v 0D
```

## 1. Connections (`∇`) and Infinitesimal Parallel Transport

```agda
module Geometry (L : SmoothRing) where
  open SmoothRing L

  record Connection (E : R → Type) : Type where
    field
      ∇ : (x : R) (d : D) → E x → E (x + fst d)
      ∇-id : (x : R) (u : E x)
           → PathP (λ i → E (0R-right x i)) (∇ x 0D u) u

  open Connection public
```

## 2. Infinitesimal Holonomy and Curvature (`curv`)

```agda
  record ShiftLaws : Type where
    field
      shiftComm : (x a b : R) → (x + a) + b ≡ (x + b) + a

  open ShiftLaws

  Curv : {E : R → Type} (S : ShiftLaws) (C : Connection E)
       → (x : R) (d₁ d₂ : D) (u : E x) → Type
  Curv {E} S C x d₁ d₂ u =
    PathP (λ i → E (shiftComm S x (fst d₁) (fst d₂) i))
          (∇ C (x + fst d₁) d₂ (∇ C x d₁ u))
          (∇ C (x + fst d₂) d₁ (∇ C x d₂ u))
```

## 3. Exercises

### Exercise 12.1: Constant Tangent Vector (`zeroVec`)
For any space `M` and point `m : M`, construct the zero tangent vector `zeroVec m : T M` whose basepoint `basePt (zeroVec m)` reduces definitionally to `m`.

```agda
  zeroVec : {M : Type} → M → T M
  zeroVec = {! !}

  basePtZeroVec : {M : Type} (m : M) → basePt (zeroVec m) ≡ m
  basePtZeroVec = {! !}
```

### Exercise 12.2: Pushing Tangent Vectors Forward (`dMap`)
Given any function `f : M → N`, define its differential (pushforward) `dMap f : T M → T N` and prove that it commutes with `basePt` definitionally.

```agda
  dMap : {M N : Type} → (M → N) → T M → T N
  dMap = {! !}

  dMapBasePt : {M N : Type} (f : M → N) (v : T M)
             → basePt (dMap f v) ≡ f (basePt v)
  dMapBasePt = {! !}
```

### Exercise 12.3: Flatness of the Trivial Bundle (`trivialConn`)
On a constant (trivial) bundle `E = λ _ → F`, define the trivial connection `trivialConn` that keeps every fiber element `u : F` constant, and prove that it satisfies `∇-id` by `refl`.

```agda
  trivialConn : (F : Type) → Connection (λ _ → F)
  trivialConn = {! !}
```
