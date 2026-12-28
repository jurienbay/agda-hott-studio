# Bonus Mini-Lecture 11: The Fundamental Group of the Circle ($\pi_1(S^1) \simeq \mathbb{Z}$)

```agda
{-# OPTIONS --cubical --guardedness #-}

module Lecture11 where

open import Cubical.Foundations.Prelude
open import Cubical.Foundations.GroupoidLaws
open import Cubical.Foundations.Equiv
open import Cubical.Foundations.Isomorphism
open import Cubical.Foundations.Univalence
open import Cubical.Data.Nat using (ℕ; zero; suc)
open import Cubical.Data.Int using (ℤ; pos; negsuc; sucℤ; predℤ; sucPred; predSuc)
```

## 0. The Universal Cover of $S^1$

```agda
data S¹ : Type where
  base : S¹
  loop : base ≡ base

sucEquiv : ℤ ≃ ℤ
sucEquiv = isoToEquiv (iso sucℤ predℤ sucPred predSuc)

Cover : S¹ → Type
Cover base     = ℤ
Cover (loop i) = ua sucEquiv i
```

## 1. Winding Paths (`wind`) and `encode`

```agda
wind : ℤ → base ≡ base
wind (pos zero)       = refl
wind (pos (suc n))    = wind (pos n) ∙ loop
wind (negsuc zero)    = sym loop
wind (negsuc (suc n)) = wind (negsuc n) ∙ sym loop

encode : {x : S¹} → base ≡ x → Cover x
encode p = subst Cover p (pos 0)
```

## 2. Decoding Along the Circle (`decode`)

```agda
windSuc : (n : ℤ) → wind (sucℤ n) ≡ wind n ∙ loop
windSuc (pos n)          = refl
windSuc (negsuc zero)    = sym (lCancel loop)
windSuc (negsuc (suc n)) =
  wind (negsuc n)                              ≡⟨ rUnit (wind (negsuc n)) ⟩
  wind (negsuc n) ∙ (refl {x = base})          ≡⟨ cong (wind (negsuc n) ∙_) (sym (lCancel loop)) ⟩
  wind (negsuc n) ∙ (sym loop ∙ loop)          ≡⟨ assoc (wind (negsuc n)) (sym loop) loop ⟩
  (wind (negsuc n) ∙ sym loop) ∙ loop          ∎

decodeLoop : PathP (λ i → Cover (loop i) → base ≡ loop i) wind wind
decodeLoop = toPathP (funExt λ n →
  subst (λ y → base ≡ y) loop (wind (transport (sym (ua sucEquiv)) n))
    ≡⟨ cong (λ p → p ∙ loop) (cong wind (uaβ (invEquiv sucEquiv) n)) ⟩
  wind (predℤ n) ∙ loop
    ≡⟨ sym (windSuc (predℤ n)) ⟩
  wind (sucℤ (predℤ n))
    ≡⟨ cong wind (sucPred n) ⟩
  wind n ∎)

decode : (x : S¹) → Cover x → base ≡ x
decode base     = wind
decode (loop i) = decodeLoop i
```

## 3. Exercises: Completing the Equivalence

### Exercise 11.1: `decode` after `encode` is the Identity
Apply path induction (`J`) on `p : base ≡ x`.

```agda
decodeEncode : {x : S¹} (p : base ≡ x) → decode x (encode p) ≡ p
decodeEncode = {! !}
```

### Exercise 11.2: `encode` after `wind` is the Identity on `ℤ`
Prove by case analysis on `n : ℤ` that transporting `pos 0` along `wind n` recovers `n`.

```agda
substComp : {A : Type} (P : A → Type) {x y z : A} (p : x ≡ y) (q : y ≡ z) (u : P x)
          → subst P (p ∙ q) u ≡ subst P q (subst P p u)
substComp P p q u =
  J (λ z' q' → subst P (p ∙ q') u ≡ subst P q' (subst P p u))
    (cong (λ r → subst P r u) (sym (rUnit p)) ∙ sym (substRefl {B = P} (subst P p u)))
    q

encodeWind : (n : ℤ) → encode (wind n) ≡ n
encodeWind = {! !}
```

### Exercise 11.3: Assemble $\Omega(S^1, \text{base}) \simeq \mathbb{Z}$

```agda
ΩS¹≃ℤ : (base ≡ base) ≃ ℤ
ΩS¹≃ℤ = {! !}
```
