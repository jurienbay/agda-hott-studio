{-# OPTIONS --cubical --guardedness #-}
module examples.U1Photon where

open import Cubical.Foundations.Prelude
open import Cubical.Foundations.GroupoidLaws

-- 1. The Circle S¹ models U(1) (phase group e^{iθ})
data S¹ : Type where
  base : S¹
  loop : base ≡ base

-- Winding / phase composition in U(1): θ₁ + θ₂
_⋆_ : base ≡ base → base ≡ base → base ≡ base
p ⋆ q = p ∙ q

-- Inverse phase (-θ)
invPhase : base ≡ base → base ≡ base
invPhase p = sym p

-- 2. Delooping BU₁ ≃ K(ℤ, 2):
--    * Point pt : BU₁ is the trivial U(1)-bundle
--    * 1-path phase : pt ≡ pt is a U(1) gauge holonomy (Wilson line)
--    * 2-cell curv : PathP (λ i → phase i ≡ phase i) phase phase
--      is the elementary electromagnetic field-strength / curvature plaquette F_{μν}
data BU₁ : Type where
  pt    : BU₁
  phase : pt ≡ pt
  curv  : PathP (λ i → phase i ≡ phase i) phase phase

-- 3. Plaquette Field Strength F_{μν} on a 2D spacetime cell (i : I, j : I):
--    Place cursor inside `{!  !}` and press Ctrl+L then Tab to see the 2D boundary square!
plaquetteCurvature : PathP (λ i → phase i ≡ phase i) phase phase
plaquetteCurvature = {!  !}

-- 4. Gauge Transformation between two flat U(1) potentials A, A' : pt ≡ pt
--    related by a gauge parameter χ : pt ≡ pt:
--    Step into the hole below to inspect the 4-sided naturality square in BU₁!
gaugeTransformSquare :
  (A A' χ : pt ≡ pt) →
  (comm : PathP (λ i → χ i ≡ χ i) A A') →
  PathP (λ i → A i ≡ A' i) χ χ
gaugeTransformSquare A A' χ comm = {!  !}

-- 5. Wilson Loop around a contractible plaquette (Stokes' Theorem in BU₁):
--    Shows how the boundary holonomy (A_bottom ∙ A_right) relates to (A_left ∙ A_top)
wilsonPlaquette :
  {x y z w : BU₁}
  (left  : x ≡ y)
  (right : z ≡ w)
  (bot   : x ≡ z)
  (top   : y ≡ w)
  (F     : PathP (λ i → bot i ≡ top i) left right) →
  left ∙ top ≡ bot ∙ right
wilsonPlaquette left right bot top F = {!  !}
