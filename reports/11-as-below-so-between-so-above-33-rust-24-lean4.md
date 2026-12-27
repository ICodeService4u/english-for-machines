# As Below, So Between, So Above: Putting Quantum Mechanics, Condensed Matter, and General Relativity on Deterministic Trial Across 33 Rust Experiments and 24 Standalone Lean 4.37.1 Proofs

**Technical Report EFM-TR-11** · **English for Machines (Discovery Forge Physics Trilogy)**  
**Date:** December 26, 2026  
**Author:** Michael Spletstoser (`ICodeService4u`), English for Machines  
**Companion Reports:** [EFM-TR-05](./05-single-gpu-formal-proof-rlvr.md) · [EFM-TR-07](./07-per-fold-delta-lora-looped-transformers.md) · [EFM-TR-09](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md) · [EFM-TR-10](./10-desktop-discovery-forge-reversible-qca-bell-one.md)  
**Artifacts & Reproducibility:** [Storefront & Open Benchmarks](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./11-as-below-so-between-so-above-33-rust-24-lean4.pdf)

---

## Abstract

What survives — and what breaks — if you try to banish `0`, `2`, negative numbers, or the imaginary unit `i = √(-1)` from mathematics and physics, and test whether the exact same algebraic constraints hold identically at the quantum, mesoscopic, and astrophysical scales?

We constructed a strict **1-to-1 cross-scale verification trilogy** spanning **Micro** (quantum mechanics, number theory, `p`-adic QM, division algebras), **Meso** (thermodynamics, electromagnetism, crystallography, spin glasses, fluid chaos, condensed matter), and **Macro** (General Relativity, Schwarzschild and Kerr black holes, N-body mechanics, division-algebra spacetimes, adelic scattering, cosmology). Across **`33` deterministic zero-dependency Rust experiments** (`57 / 57` unit tests, `0` external crates, `0` warnings) and **`24` standalone pure Lean 4.37.1 proof files** (`0 sorryAx`, `0 native_decide`, `0` Mathlib / external Lean dependencies, standard kernel axioms `[propext, Classical.choice, Quot.sound]` only), we prove literal algebraic congruence across all three scales:

1. **Mono-sign physics (all-positive OR all-negative) dies at every scale:** Positive-only ultrametric Born QM is unconditionally trapped at `S <= 2` (`0 / 500,000` constructive interference); positive-only (`U + T·S`) and negative-only (`-U - T·S`) free energy yield `0` phase transitions; Lenz-flipped positive Maxwell explodes `1.30 × 10¹⁷×` by step `60`; negative fluid viscosity blows up `5.72 × 10¹⁰×`; all-positive `(+,+,+,+)` and all-negative `(-,-,-,-)` spacetime signatures both admit `0 / 28,560` light rays; and all-negative-mass gravity binds `0 / 100` pairs.
2. **Imaginary numbers are pure real geometry (`J`) everywhere:** The real integer quarter-turn matrix `J = [[0, -1], [1, 0]]` (`J² = -I, J⁴ = I`) achieves `5,625 / 5,625` exact `ℂ`-isomorphism in Micro, conserves symplectic Maxwell wave energy to `1.62 × 10⁻¹⁵` over `2,000` FDTD steps in Meso, and matches complex Event Horizon Telescope VLBI fringes (`28` baselines, `56` closure triangles) and LIGO chirp matched filtering (`4,096` samples, SNR `12.236`) to **`max_diff = 0.0`** in Macro.
3. **Zero-erasure reversibility underlies macroscopic structure at every scale:** Margolus bijections (Micro), `100.000%` bit-exact `2N` Kac Ring Poincare recurrence (Meso), and `1,000,000`-step symplectic Velocity-Verlet conservation (`|dE/E| <= 6.80 × 10⁻¹¹`, Macro).
4. **Prime `2` and prime `3` lock flat-space stability:** Flat crystals strictly permit `{1, 2, 3, 4, 6}` and **forbid `5` and `7`** (`SL(2, Z)` proved in Lean 4); Pauli exclusion prevents bosonic `-N^(7/5)` bulk collapse while spin-`2` degeneracy locks even `2n²` principal shells (Madelung noble-gas closures `[2, 10, 18, 36, 54, 86, 118]`) and 2-electron covalent pairing; Schwarzschild black holes lock onto `{r_s = 2, r_ph = 3, r_ISCO = 6 = 2·3}` with GR precession factor `6 = 2·3` (Mercury `42.9807 arcsec/century`); and Ehrenfest proves `D = 3` (`3+1 = 4D` spacetime) is uniquely stable for `D >= 3` (and unique for closed Keplerian ellipses, whereas `D = 2` gives bounded logarithmic rosettes and `D = 7` collapses in `2,557` steps).
5. **Prime `7` and `168` (`|PSL(2, 7)|` / Hurwitz `(2, 3, 7)`) rule curved hyperbolic & `p`-adic boundaries everywhere:** Logistic Period-3 chaos opens at `r_3 = 1 + 2√2` (`1 + Tsirelson`), solving **`r² - 2r - 7 = 0`**; prime `7` returns in negatively curved `{7, 3}` Klein-quartic carbon Schwarzites (`24` heptagons, `g = 3`, `|Aut| = 168`); `Q_7` Bruhat-Tits trees converge `49×` per level to Tsirelson (`1.89 × 10⁻¹⁰` gap) and Gubser AdS/CFT slope `-4.00000088`; division-algebra spacetimes stop at `10D` (`O`) before `18D` Sedenions shatter `10,000 / 10,000` via `168` zero-divisor pairs; and Hurwitz `(2, 3, 7)` uniquely minimizes hyperbolic defect at `1/42` across all `Nat³` in Lean 4 (beating `{3, 7}` `(3, 3, 7)` by `8.0×`).

The mathematical laws and tasks from all `33` trials (paired with the `24` archived Lean 4.37.1 reference proof templates, `23/24` mapped directly to task families) have been ported into parameterized clean-room procedural RLVR factories with exact deterministic algebraic and verdict verification (`$0.00` per-rollout judge API cost, `1.000` oracle / `0.000` nop) to train our sovereign model **Julie**.

---

## 1. Complete 11-for-11 Trilogy Mirror: Micro ↔ Meso ↔ Macro

| # | Micro (Quantum & Number Theory) | Meso (Thermo, EM, Crystals, Chaos) | Macro (General Relativity & Cosmology) | Classification |
|---:|---|---|---|---|
| **1** | Non-negative ultrametric Born QM unconditionally trapped at **`S <= 2`** (`0/500,000` constructive); signed `Q_p` overshoots to `S = 4` | `F_+ = U+TS` & `F_- = -U-TS` give **`0`** transitions vs. `F = U-TS` (`273.18 K`, `333.33 K`); bounded `T < 0` dumps `+64` heat into `T > 0` | `(+,+,+,+)` & `(-,-,-,-)` give **`0 / 28,560`** null rays vs. `216` in `(-,+,+,+)`; Virial `dE/d<K> = -1.000`, `100/100` vs. `0/100` bound | **Mixed-Sign Survived / Mono-Sign Falsified** |
| **2** | `Q_3`/`Q_7` strong triangle (`0/100,000` violations per prime) + reversible Margolus gates (`0` Garden-of-Eden) | Kac Ring (`N=1000`) **`100.000%`** `2N` recurrence, `5/5` reversals; SK spin glass `K_u`: `0.4401 (N=16) → 0.3673 (N=64)` vs. rnd `0.4333` (`N=64`) *(finite-N caveat)* | Velocity-Verlet `10^6` steps `\|dE/E\| <= 6.80e-11` vs. Euler `24.77%` drift; `0/10,296` `p`-adic partial ball overlaps per prime (`100%` zero local gradient) | **Reversibility Survived / Smooth `p`-adic & Small-N Caveats** |
| **3** | Modal Hardy holds `6/6` primes; **`p = 7` minimal** oblique `O(2, F_p)` (`\|O(2,F_7)\| = 16` vs. `8`) | `SL(2,Z)` & `SL(3,Z)` crystal orders strictly **`{1, 2, 3, 4, 6}`** (`0` of order `5, 7`); Ising `D=1` `m=0`, `D=2` `T_c=2.269`, `D=3` `T_c≈4.51` | Schwarzschild `{r_s=2, r_ph=3, r_ISCO=6}` (`b_crit=5.196152`); Ehrenfest `V'' ~ (4-D)` uniquely stable for **`D >= 3`** at **`D = 3`** (closed ellipses; `D = 2` bounded rosettes, `D = 7` collapses in `2,557` steps) | **Survived (`7`-Flat & `D=7` Falsified)** |
| **4** | Real `J` `5,625/5,625` exact `ℂ`-iso; `Q_3`/`Q_7` Bruhat-Tits trees + `χ_p` hit `2.500`/`2.771` (`k=1`) → `2.8284271246` (`Q_7, k=6`, `O(p^-2k)`) | Real-`J` Maxwell Yee drift **`1.62e-15`** vs. Lenz-flipped **`1.30e17×`** blow-up; 8-slit `7` dark fringes (`vis=1.0`) vs. `0`; Fabry-Perot `361×` vs. `1×` | Gubser `Q_7` AdS/CFT slope **`-4.00000088`** (Gauss err `< 6.7e-14`); real-`J` VLBI/LIGO **`max_diff = 0.0`** vs. `3.86×` SNR loss without phase | **Real-`J` & Trees Survived / Pos-Only Falsified** |
| **5** | `<3, 7>` additive semigroup banishes `2` with Frobenius number `g(3,7) = 11` | Circle-map `{1/2, 1/3, 2/3}` locking beats `{1/7, 2/7, 3/7}` by **`23.34×`** (`K=0.8`) and `9.89×` (`K=1.0`); golden mean width `5.89e-7` (`K=1.0`) | Kirkwood `2:1` (`Δe=0.0974`) & `3:2` (`0.1339`) exceed `7:3` (`0.0131`) & `3:7` (`0.0052`); Galilean `1:2:4` Laplace chain `100%` bound | **Survived (`2`-Free Dominance Falsified)** |
| **6** | `{3,7}` yields `112` internal cousin primes (`1..15` digits), loses odd-length prime density to `{1,3}` via `mod 11` `O(1/√k)` | Feigenbaum `2^k` `δ → 4.66895`; Period-3 chaos opens at **`r_3 = 1 + 2√2`** (`r² - 2r - 7 = 0`, err `3.32e-8`); all periods `1..12` coexist at `3.83` | GR perihelion precession locks onto **`6 = 2·3`** (Mercury **`42.9807 "/cy`**); `10,000`-ratio KAM noble irrationals `100%` stable vs. `{3,7}` `33.3%` | **Survived** |
| **7** | `mod3[1:n+3, 2:n+7]` globally hits `2`-free `{1,4,7}` (Lean 4); `0` odd-only cycles across `1,336,919` cycles | Burgers `ν=+0.08` smooth decay vs. **`ν=-0.08` UV blow-up `5.72e10×`**; Carnot **`0 / 10,000`** violations (`max η = 0.9672 < 1`) | All-neg-mass **`0 / 100`** bound; Bondi `(+M,-M)` runs away to `v = 25` at **`P=0, K=0`**; Buchdahl `0` static stars `<= 9/4` (`r_s = 2M` collapse) | **Survived (`ν<0` & All-Neg Mass Falsified)** |
| **8** | `-1` non-square in `F_3, F_7`; `2` non-square mod `3, 21` (`3² ≡ 2 mod 7`) | RLC discriminant `Δ = b² - 4mk` cleanly separates underdamped, critical (`6.635 s` fastest non-oscillatory), overdamped (`RK4 <= 1.56e-10`) | Kerr `M² - a²` splits 2 horizons / extremal (`29.2893%` max Penrose) / naked (`0` real roots); ergosphere split `E_0=1 → -5.88 + 6.88` | **Survived** |
| **9** | Fano `PG(2,2)` `\|Aut\| = 168`, `8D` Octonions `344/168`, **`16D` Sedenions shatter into `168` ZD pairs** | Pauli principal `2n²` capacities `[2,8,18,32,50,72]` & Madelung noble-gas closures `[2,10,18,36,54,86,118]`, fermion `-N^1.00` vs. **boson collapse `-N^(7/5)` & `-N^(5/3)`**; Altland-Zirnbauer `2+8 = 10` | Division-algebra `SL(2,K)` spacetimes `3D/4D/6D/10D` pass `0/10,000` fails; **`18D` Sedenions fail `10,000/10,000` (`168` ZD pairs)** | **Survived (`16D/18D` & Bosons Falsified)** |
| **10** | Ostrowski Adelic Product `\|x\|_∞ · Π_p \|x\|_p = 1` (`100,000 / 100,000` exact) | Langevin FDT `<x²>=kT/k` & `D/μ=kT` max err **`0.939%`**; Kramers-Kronig causal **`0.00012%`** vs. acausal **`200.0%`** | Freund-Witten Adelic Veneziano **`A_∞ · A_primes = 1.000000000000`** (`err 1.33e-15`, `168` primes `p<=997` via zeta; naive truncation diverges `10^34..10^50`) | **Causal/Adelic Survived / Naive Falsified** |
| **11** | Hensel `√(-1)` lifts in `Q_5, Q_13, Q_37, Q_73` (0 in `Q_3, Q_7`); **Hurwitz `(2,3,7)` unique min `1/42`** | Euler carbon holds `7/7` (`C_60` `12` pentagons, graphene `6`-gons, Schwarzites `12(g-1)` heptagons); explicit `PSL(2,7)` Klein quartic `F_7=24, \|Aut\|=168` | FRW turnaround only `k=+1`; Hurwitz `(2,3,7)` unique min `1/42` (`8×` over `(3,3,7)`); super-extremal Kerr Hensel-lifts in `Q_5, Q_13` (`0` in `Q_3, Q_7`) | **Survived (`2`-Free `(3,3,7)` Falsified)** |

---

## 2. Complete 24-for-24 Standalone Pure Lean 4.37.1 Proof Ledger (`0 sorryAx`, `0 native_decide`, `0` External Deps)

| # | Micro (`8` Files) | Meso (`8` Files) | Macro (`8` Files, `67` Audited Theorems) |
|---:|---|---|---|
| **1** | `UltrametricCHSHCeiling.lean` (`so2_padic_chsh_ceiling`) | `FreeEnergyAndCarnot.lean` (mono-sign `0` flips, Carnot `< 1`, `T < 0`) | `AstroSignatureAndVirial.lean` (definite `0` null rays, Virial `E = -K < 0`) |
| **2** | `PadicHenselAndUltrametric.lean` (`Q_5/37/73` lifts, `p=7` minimal `O(2)`) | `KacRingAndUltrametricSpinGlass.lean` (`2N` recurrence ∀`N>0`, isosceles) | `UltrametricGravityAndTreeGauss.lean` (`0` partial overlap, tree Gauss flux) |
| **3** | `Frobenius37.lean` (`g(3,7) = 11`, `2` unreachable) | `CrystallographicRestriction.lean` (`SL(2,Z)` strictly `{1,2,3,4,6}`, bans `5,7`) | `Schwarzschild236.lean` (unique rational `{r_s=2, r_ph=3, r_ISCO=6}`) |
| **4** | `PrimeFieldAndQuarterTurn.lean` (`J²=-I`, `15 ≠ x²+y²+z²`, Sedenion ZD) | `MaxwellQuarterTurnAndDamping.lean` (Yee invariant vs. `(1+r²)^n`, RLC `Δ`) | `EhrenfestD3Stability.lean` (unique stability at `D = 3`, `4 - D` sign) |
| **5** | `Collatz147Global.lean` (`global_convergence_to_147` ∀`n >= 1`) | `Period3AndFeigenbaumParity.lean` (Li-Yorke graph, `r² - 2r - 7 = 0`) | `BuchdahlAndBondiNegativeMass.lean` (neg-mass repel, Bondi `P=K=0`, `4R>9M`) |
| **6** | `Mod21Reciprocity.lean` (`-1`, `2` residues, parity obstruction) | `PauliShellsAndEulerCarbon.lean` (even shells, `Σ(6-k)F_k = 12(1-g)`) | `KerrHorizonAndPenrose.lean` (`M²-a²`, Penrose `E_2 > E_0`, precession `6`) |
| **7** | `FanoOctonion168.lean` (`PG(2,2)` axioms, `344/168` Octonions, `0` axioms) | `Ising1DAndBott8Fold.lean` (`0 <= λ_- < λ_+` 1D ban, `2+8 = 10` AZ) | `DivisionAlgebraSpacetime10D.lean` (`3D/4D/6D/10D` vs. `18D` ZD witness) |
| **8** | `FanoAut168AndHurwitz.lean` (`\|GL(3,F_2)\|=168`, `(2,3,7)` unique min) | `HyperbolicSchwarziteHurwitz.lean` (`{7,3}` `F_7=24`, `(2,3,7)` unique min) | `FriedmannAndHurwitzCosmology.lean` (FRW `k=+1` turnaround, `(2,3,7)` min) |

---

## 3. Honest Falsifications & Scientific Caveats

Reality cares zero for any hypothesis. Six bold intuitions were explicitly falsified and documented honestly:
1. **Mono-sign universes (both all-positive and all-negative)** fail across quantum CHSH, thermodynamics, electromagnetism, viscous fluids, spacetime light cones, and negative-mass gravity.
2. **Banishing prime `2`** fails in Collatz parity, even `2n²` shell capacities and 2-electron covalent pairing (while Pauli exclusion itself prevents `-N^(7/5)` bosonic bulk collapse), flat crystallography, orbital resonances (`2:1`, `1:2:4`), Schwarzschild `{2, 3, 6}`, and Hurwitz hyperbolic minimality (`8×` penalty for `(3, 3, 7)`).
3. **Macroscopic `D = 7` spatial orbits and flat `7`-fold crystals** are mathematically impossible (`D = 7` collapses in `2,557` steps; `SL(2, Z)` bans `5` and `7`). Prime `7` belongs strictly to curved hyperbolic and `p`-adic geometry.
4. **`16D`/`18D` Sedenion physics** shatters `99.88%` of generic norm-composition checks in `16D` (`9,988 / 10,000`) and `100%` in `18D` (`10,000 / 10,000`) via `168` zero-divisor pairs.
5. **Naive real-axis truncation of the Freund-Witten Adelic amplitude** diverges to `10³⁴..10⁵⁰`; Riemann zeta analytic continuation is mandatory to recover `A_∞ · Π_p A_p = 1`.
6. **Finite-`N` Sherrington-Kirkpatrick spin glasses** (`N = 16, 64`) exhibit a clean downward trend in scale-free Parisi ultrametricity (`K_u: 0.4401 → 0.3673` vs. random `0.4333` at `N = 64`), confirming exact `K_u = 0` is strictly an `N → ∞` thermodynamic limit.

---

## 4. From Discovery Exhaust to Clean-Room Sovereign RLVR Fuel

The mathematical laws and tasks from all `33` deterministic Rust experiments (paired with the `24` archived pure Lean 4.37.1 proof templates, `23/24` mapped directly to task families) have been converted into parameterized clean-room procedural RLVR factories with exact deterministic algebraic and verdict verification (including 50/50 Survival-vs-Falsification counterexample tasks, verified `1.000` oracle / `0.000` nop, zero external LLM API calls, zero closed-model teacher distillation, `$0.00` per-rollout judge API cost) to train our sovereign open-weight model **Julie**. AI coding agents assisted with Rust sweeps, Lean proof engineering, and report compilation; all theorems compiled directly in Lean 4.37.1 and all numerical sweeps ran deterministically on local hardware.

*Be the tide. Raise all intelligence.*
