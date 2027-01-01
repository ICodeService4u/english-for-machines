# Domains Are Dead: Why Astrophysics, SaaS, Chemistry, and Finance Run on the Same Generalist Reasoning Stack

**Technical Report EFM-TR-03** · **English for Machines**  
**Date:** December 8, 2026 *(Updated December 10, 2026: corrected Spearman rank correlation from `0.96` to exact `0.89` across 7 enterprise/science worlds / `0.90` across all 8 worlds, harmonized exact-ratio RER rounding, clarified ladder gating on Table 4.1, and linked the open-source 627-task Harbor Hub release)*  
**Authors:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`) and the English for Machines research team  
**Zenodo DOI:** [`10.5281/zenodo.25817829`](https://doi.org/10.5281/zenodo.25817829)  
**Companion Reports:** [EFM-TR-01: Zero Gradient at the Frontier](./01-zero-gradient-at-the-frontier.md) · [EFM-TR-02: No Planted Traps (4K Schematics)](./02-no-planted-traps-4k-schematics.md)  
**Artifacts & Reproducibility:** [Harbor Hub (`icodeservice4u`)](https://hub.harborframework.com/datasets/icodeservice4u/efm-records) · [Catalog & Technical Reports](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./03-domains-are-dead-generalist-reasoning-stack.pdf)

---

## Abstract

Post-training data procurement is still organized around human job titles and industry verticals: labs commission separate "Astrophysics," "SaaS," "Corporate Finance," "Biotech," "Chemistry," and "Cybersecurity" RL environments under the assumption that each vertical demands distinct domain training data and measures distinct model capabilities. We test that assumption directly across **1,000 paired code-graded episodes (`500` tasks × `2` open-weight reasoning checkpoints) spanning `8` completely unrelated invented synthetic worlds** within an **`847`-task audited corpus** (`764` records tasks from `EFM-TR-01`, `40` formal-math obligations, and `43` schematics from `EFM-TR-02`)—all verified deterministically in standalone compiled Rust or Lean 4 with zero LLM judges and zero real-world contamination.

Our empirical findings falsify domain-siloed post-training on three independent fronts:

1. **Astrophysics, SaaS, Biocomputing, Biotech, and Formal Math scale in lockstep on one generalist reasoning stack:** Moving from open-weight `DeepSeek V3.2` to `DeepSeek V4 Pro`—with **zero domain-specific fine-tuning on any of our invented worlds**—lifted accuracy on **8 of 8 worlds (`0` regressions)** from **`58.8%` (`294 / 500`)** to **`81.2%` (`406 / 500`, `+22.4` percentage points)**. Measured as exact **residual error reduction** `(V4 − V3.2) / (N − V3.2)`, five wildly different fields dropped errors by virtually the exact same fraction simultaneously: **Astrophysics Observatory `62.5%`**, **Biocomputing Lab `61.5%`**, **SaaS Operations `61.4%`**, **Formal Mathematics (Lean 4) `58.6%`**, and **Biotech Assay Lab `57.9%`**.
2. **Cross-domain convergence at the frontier (`0.0%` variance across vertical labels):** Across four radically different professional verticals—*Astrophysics* (`Sky Lab`, 3 live apps), *SaaS Operations* (`SaaS R1`), *Analytical Chemistry* (`Chemistry Lab`, 4 live apps), and *Accounting* (`Accounting Firm`, 4 live apps), totaling **`371` clean pre-audited tasks**—frontier models converged to **`0 / 371` (`0.0%`)** verified frontier failures. Swapping the domain skin from telescope observing queues to SaaS ARR billing schedules to LIMS assay benches changed frontier difficulty by `0.0` percentage points.
3. **Within-domain divergence by cognitive/perceptual primitive (`0.0% → 30.0%` on balanced `N = 10` worlds; up to `100.0%` on small-`N` v9.5 strata):** Conversely, holding the vertical label constant (*Engineering Blueprints*, `EFM-TR-02`) while varying only the underlying visual-spatial primitive swung `Gemini 4 Neon` task-level Pass-1 failure rates from **`0.0%` (`0/10` Rail Yard rectilinear schematics)** to **`10.0%` (`1/10` Multi-Layer PCB)**, **`30.0%` (`3/10` Patrol Cutter occlusion + braid)**, **`30.0%` (`3/10` Naval Hull drydock contours)**, **`100.0%` (`1/1`, `1/2` runs 3D Cutaway + Backplane, `N = 1`)**, and **`100.0%` (`2/2`, `0/4` runs Civil/Hydro 1-ft organic contours, `N = 2`)** (`10/43` = `23.3%` overall, `89×` jump).

**Domains are dead as a capability and RL-budget taxonomy.** Post-training teams should stop buying environments by vertical skin and instead allocate compute along **four orthogonal cognitive and perceptual primitives**: (1) symbolic record reconciliation, (2) dense native-pixel spatial geometry, (3) formal kernel-verified deduction, and (4) zero-luck adversarial control.

---

## 1. Motivation: The Fallacy of Vertical-Siloed Post-Training

Enterprise and scientific AI roadmaps routinely mirror university departments and corporate org charts. Teams budget separate data contracts for *Astrophysics*, *SaaS Operations*, *Accounting*, *Biotech*, *Analytical Chemistry*, and *Cybersecurity*, expecting that:
- An environment wearing an "Astrophysics" skin tests qualitatively different reasoning than an environment wearing a "SaaS" skin.
- Covering `N` vertical skins produces `N` independent axes of RL generalization.
- Adding harder domain vocabulary (e.g., observing queues, ICP-MS dilution factors, ASC 606 revenue schedules) prevents frontier saturation.

Because every world in **English for Machines** is an original invented universe (zero real companies, zero scraped textbooks, zero pre-training leakage), our `19`-job HUD evaluation ledger lets us run a clean controlled test: **When a single general reasoning upgrade lands, do Astrophysics and SaaS move independently—or do they move as one stack?**

---

## 2. Controlled Cross-Domain Experimental Design (`500` Paired Tasks, `8` Worlds)

We evaluate two MIT-licensed open-weight models—`deepseek/deepseek-v3.2` and `deepseek/deepseek-v4-pro`—on the exact same **`500` QA-certified Golden tasks** (`1,000` graded episodes, `23,799` tool calls, `$56.86` V4 Pro hosted HUD spend, `--remote`, `max_steps=100`, `0` API errors) across **8 completely unrelated synthetic worlds**:

- **7 Enterprise & Scientific Worlds (`460` tasks, Rust `factory_core` binary grader, `0` LLM judges):** *SaaS Firm* (`90`), *Biocompute Lab* (`73`), *Assay Lab* (`69`), *Sky Lab / Astrophysics* (`68`, 3 live apps), *Security Firm* (`56`), *Finance Firm* (`52`), and *Water Lab* (`52`).
- **1 Formal Mathematics World (`40` theorem obligations, cleanroom Rust `efmc` → Lean 4 kernel with `0 sorryAx` & SHA-256 spec lock):** *Discovery-Room-1* (`40`).

Crucially, **neither model was fine-tuned on any of these 8 worlds.** Every company name, SKU, database schema, telescope instrument, policy memo, and proof obligation is synthetic and held private prior to evaluation. To compare scaling cleanly across worlds with different starting baselines, we report both **raw percentage-point lift** (`Δ = V4 − V3.2`) and exact **Residual Error Reduction (RER)** = `(V4 − V3.2) / (N − V3.2)`, which measures what exact fraction of `V3.2`'s remaining errors `V4 Pro` eliminated.

---

## 3. Empirical Finding 1: Astrophysics and SaaS Scale on the Exact Same Generalist Stack

Table 1 reports the complete `1,000`-episode paired benchmark across all **8 unrelated invented worlds** (`19` reproducible HUD jobs).

| # | Synthetic World (Domain Skin) | Verifier | Tasks | DeepSeek V3.2 | DeepSeek V4 Pro | Raw Lift (`Δ`) | Residual Error Reduction (RER) | DPO Pairs | HUD Jobs (`V3.2` → `V4 Pro`) |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| 1 | **Sky Lab** (*Astrophysics, 3 apps*) | Rust `factory_core` | 68 | 52/68 (76.5%) | 62/68 (91.2%) | +14.7 pp | **62.5%** | 18 | `e918dd33`,`2e9b8eaf` → `6d1ce115`,`398f950a`,`fbf72dd7` |
| 2 | **Biocompute Lab** (*Bioinformatics*) | Rust `factory_core` | 73 | 47/73 (64.4%) | 63/73 (86.3%) | +21.9 pp | **61.5%** | 24 | `4a39fae7` → `6e5e9542` |
| 3 | **SaaS Firm** (*B2B SaaS ARR Ops*) | Rust `factory_core` | 90 | 46/90 (51.1%) | 73/90 (81.1%) | +30.0 pp | **61.4%** | 29 | `98cdc2d5` → `36237bfe` |
| 4 | **Formal Math** (*Lean 4 Proofs*) | Rust `efmc` → Lean 4 | 40 | 11/40 (27.5%) | 28/40 (70.0%) | **+42.5 pp** | **58.6%** | 17 | `4ffda3c7` → `18639887` |
| 5 | **Assay Lab** (*Biotech Wet Lab*) | Rust `factory_core` | 69 | 50/69 (72.5%) | 61/69 (88.4%) | +15.9 pp | **57.9%** | 17 | `e8d211a5` → `82cddc76` |
| 6 | **Security Firm** (*Cybersecurity Ops*) | Rust `factory_core` | 56 | 28/56 (50.0%) | 42/56 (75.0%) | +25.0 pp | **50.0%** | 18 | `51dea305` → `277fc093` |
| 7 | **Finance Firm** (*Corporate Finance*) | Rust `factory_core` | 52 | 25/52 (48.1%) | 36/52 (69.2%) | +21.2 pp | **40.7%** | 17 | `618c3e32` → `72d54ab2` |
| 8 | **Water Lab** (*Analytical Chemistry*) | Rust `factory_core` | 52 | 35/52 (67.3%) | 41/52 (78.8%) | +11.5 pp | **35.3%** | 14 | `3e5afb75` → `7a4dee9d` |
| **All** | **8 Unrelated Invented Worlds** | **Rust / Lean 4** | **500** | **294/500 (58.8%)** | **406/500 (81.2%)** | **+22.4 pp** | **54.4%** | **154†** | **9 V3.2 jobs → 10 V4 Pro jobs (`$56.86`)** |

*(†`DPO Pairs` = bidirectional discordant tasks where one checkpoint passed and the other failed: `133` V4-Pro-only wins + `21` V3.2-only wins = `154` total.)*

Look closely at the **Residual Error Reduction (RER)** column:
- **Astrophysics Observatory (`Sky Lab`):** **`62.5%`** of remaining errors eliminated (`76.5% → 91.2%`).
- **Biocomputing Lab (`Biocomp R1`):** **`61.5%`** of remaining errors eliminated (`64.4% → 86.3%`).
- **SaaS Operations (`SaaS R1`):** **`61.4%`** of remaining errors eliminated (`51.1% → 81.1%`).
- **Formal Mathematics (`Discovery-Room-1`):** **`58.6%`** of remaining errors eliminated (`27.5% → 70.0%`).
- **Biotech Assay Lab (`Biotech R1`):** **`57.9%`** of remaining errors eliminated (`72.5% → 88.4%`).

Five fields that share almost zero surface vocabulary—telescope observing queues, SaaS churn/ARR reconciliations, bioinformatics pipelines, wet-lab assay batches, and formal Lean 4 theorems—all experienced the **exact same ~60% proportional error collapse** from a single general reasoning upgrade. Across the 7 enterprise/science worlds, the domain difficulty ordering between `DeepSeek V3.2` and `DeepSeek V4 Pro` is strongly preserved (**Spearman rank correlation `ρ = 0.89`** across the 7 enterprise/science worlds; **`ρ = 0.90`** across all 8 worlds including Formal Math).

Why? Because once a language model has broad pre-training literacy, reconciling a telescope schedule against weather-override memos and reconciling a SaaS billing ledger against amended contract tiers execute on the **exact same underlying generalist reasoning stack**: multi-document retrieval, temporal state tracking, rule precedence resolution, and exact arithmetic verification.

---

## 4. Empirical Finding 2: Zero Cross-Domain Variance vs. 100% Within-Domain Primitive Divergence

The sharpest proof that **domains are dead** comes from placing our `EFM-TR-01` and `EFM-TR-02` frontier results side by side:

### 4.1 Cross-Domain Convergence (Different Domains, Same Primitive → Identical Ceiling)
Take four completely different professional domains from `EFM-TR-01`, all executing the **Symbolic Record Reconciliation** primitive (text files + stateful operational apps):

| Domain Skin | Tool Surface | Clean Screened Tasks | Verified Frontier-Rung Fails | Frontier-Rung Clear Rate† |
|---|---|---:|---:|---:|
| **Astrophysics Observatory** (*Sky Lab*) | 4 file + 3 live apps | 93 | **0** | **100.0%** |
| **SaaS Operations** (*SaaS Firm*) | 4 file tools | 105 | **0** | **100.0%** |
| **Analytical Chemistry** (*Chemistry Lab R2*) | 4 file + 4 live apps (33 tools) | 88 | **0** | **100.0%** |
| **Accounting Firm** (*Finance R2*) | 4 file + 4 live apps (30 tools) | 85 | **0** | **100.0%** |
| **Combined Across 4 Unrelated Domains** | **Up to 362 files + 4 apps** | **371** | **0 / 371** | **100.0%** |

*(†Note on ladder gating: HUD screening follows our Small (`Claude Haiku 5.5`) → Mid (`Sonnet 5.5` / `Gemini 3.8 Flash`) → Frontier (`Opus 5.5` / `Gemini 4 Neon`) escalation ladder, so tasks cleared by Small or Mid are not re-billed on HUD Frontier; every Mid-rung fail in Sky Lab and SaaS passed HUD Frontier, and in-house Frontier swept `44 / 44` Tier-5 tasks across Chemistry Lab (`20/20`) and Accounting Firm (`24/24`).)*

Changing the domain skin across *Astrophysics*, *SaaS*, *Chemistry*, and *Accounting* changes frontier failure rate by **exactly `0.0` percentage points**. Even across all 9 synthetic worlds (`764` clean tasks), total frontier fails sit at `0.26%` (`2/764`).

### 4.2 Within-Domain Divergence (Same Domain, Different Primitive → `0%` to `30%` on Balanced `N = 10` Worlds; Up to `100%` on Small-`N` Strata)
Now hold the domain label **completely fixed**—*Engineering Blueprints* (`EFM-TR-02`, `43` frontier-screened tasks evaluated on `Gemini 4 Neon`, `0` planted verbal traps)—and vary **only the geometric/perceptual primitive**:

| World Inside One Domain (*Engineering Blueprints*) | Underlying Visual-Spatial Primitive | Frontier-Screened Tasks | Task-Level Pass-1 Fail Rate |
|---|---|---:|---:|
| **Rail Yard Interlocking** (`RLY`) | Discrete rectilinear schematic / schedule | 10 | **0.0%** (`0/10`) |
| **Multi-Layer PCB Gerber** (`PCB`) | Split-plane trace crossing count | 10 | **10.0%** (`1/10`) |
| **Patrol Cutter Blueprints** (`NAV-2`) | Pass-behind occlusion + braided loom | 10 | **30.0%** (`3/10`) |
| **Naval Hull Cyanotypes** (`NAV-1`) | Curved drydock elevation contours | 10 | **30.0%** (`3/10`) |
| **3D Cutaway + Backplane** (`MME_082`) | Curved backplane harness crossing | 1 | **100.0%** (`1/1`, `1/2` runs; `N = 1`) |
| **Civil & Hydro Topography** (`MME_083–084`) | Dense equal-ink 1-ft organic contours | 2 | **100.0%** (`2/2`, `0/4` runs; `N = 2`) |

**Across text-and-app records worlds, swapping the professional vertical label produced `0.0` pp variance in frontier clear rates across four verticals (`0/371`; `2/764` overall), whereas varying the geometric primitive inside *Engineering Blueprints* drove task-level Pass-1 fail rates from `0.0%` to `30.0%` across balanced `N = 10` worlds (and up to `100%` on small-`N` v9.5 strata).** Calling a benchmark "Astrophysics" or "Engineering" tells you nothing about whether it produces RL gradient. Only the **cognitive/perceptual primitive** determines whether a frontier model clears it at `100%` or fails at `10%–100%` (`23.3%` pooled across the 6 schematic families).

---

## 5. Replacing Vertical Silos With the 4-Axis Cognitive Primitive Stack

If domains are dead as a post-training organizing principle, what replaces them? Our `847`-task audited corpus (plus our adversarial-game benchmarks) points cleanly to a **4-axis cognitive primitive taxonomy**:

| Primitive Axis | What It Actually Tests | Measured Frontier Signal | Measured Open-Weight Signal | Best Post-Training Use |
|---|---|---|---|---|
| **1. Symbolic Record Reconciliation** | Multi-doc lookup, temporal overrides, stateful app mutations | Saturated (`0.26%` across 9 domains; `0/371` in Astro/SaaS/Chem/Acct) | High (`DeepSeek V3.2 61.5% → V4 Pro 82.2%` on matched 7-world subset, `53.7%` pooled RER; `62.9%` across all 9 worlds) | Open-weight tool-use RLVR & SFT/DPO |
| **2. Dense Native-Pixel Spatial Geometry** | Equal-ink contours, braided looms, pass-behind occlusions, Gerber splits | High (`23.3%` Neon fails across 43 tasks; `89×` over Axis 1; `0` verbal traps) | Very high (`Qwen 3.6 Plus 0.0% → 55.0%` via guarded partial Rust on full `T1`) | Frontier VLM RLVR & multimodal evals |
| **3. Formal Kernel-Verified Deduction** | Proof synthesis, invariant discovery, zero-sorry Lean 4 compilation | Strong scaling (`>750×` faster Rust `efmc` checker, SHA-256 spec lock) | Massive (`DeepSeek V3.2 27.5% → V4 Pro 70.0%`, `+42.5 pp`) | Mathematical reasoning & verified codegen |
| **4. Zero-Luck Adversarial Control** | Exact minimax search, multi-step kinematic planning under zero noise | High (*Upstream* T2 `Sonnet 0%`; *Park It* `Opus 58.3%`; `66/66` bots `0%`) | High (`Haiku 0/12` on *Park It*) | Long-horizon search & planning RLVR |

This lockstep scaling (`ρ = 0.89–0.90`) suggests that training on Axis 3 (Formal Math), Axis 4 (Adversarial Search), or Axis 1 (Cross-Domain Symbolic Reconciliation) is likely to transfer across vertical skins simultaneously because Astrophysics, SaaS, Biotech, and Finance all run on the same underlying generalist reasoning stack.

---

## 6. Strategic Implications for Post-Training & Data Procurement

1. **Stop commissioning RL environments by vertical label.** Buying 10 separate text-and-app "domain rooms" (*Astrophysics*, *SaaS*, *Chemistry*, *Accounting*, *Finance*, *Biotech*) does not give a frontier model 10 distinct capability challenges—it gives you 10 cosmetic skins on the same saturated symbolic primitive.
2. **Optimize for primitive diversity, not vocabulary diversity.** One genuine shift in primitive (from rectilinear text/app reconciliation to equal-ink 4K engineering schematics) produces **`89×` more frontier gradient** (`23.3%` vs. `0.26%`) than inventing five new industry verticals, while shifting into formal Lean 4 deduction unlocks **`+42.5 pp`** open-weight scaling (`27.5% → 70.0%`).
3. **Train open-weight generalists on clean multi-world symbolic curricula + formal deduction.** Because a single general reasoning upgrade cuts errors by **`~60%` simultaneously across Astrophysics, SaaS, Biocomputing, Biotech, and Formal Math**, verified multi-domain open-weight RLVR and DPO traces (e.g., our `154` same-task V4-Pro-vs-V3.2 DPO pairs across 8 worlds) lift every vertical at once without brittle domain overfitting.
4. **Audit benchmarks by primitive failure mode, not domain prestige.** A "PhD Astrophysics" task that runs on plain CSV/Markdown lookups is easier for a frontier agent than a "2-sheet shipyard drydock blueprint" with 1-ft curved elevation contours.

---

## 7. Reproducibility & Public Verification Artifacts

Every figure in this report maps to reproducible HUD jobs, compiled Rust/Lean 4 verifiers, and public runnable free samples:

- **Companion Reports:** [EFM-TR-01: Zero Gradient at the Frontier](./01-zero-gradient-at-the-frontier.md) · [EFM-TR-02: No Planted Traps (4K Schematics)](./02-no-planted-traps-4k-schematics.md)
- **Open-Source 9-World Records Suite (All 627 Certified Tasks + Rust `factory_core` Verifiers, Zero LLM Judges):** [Harbor Hub (`icodeservice4u`)](https://hub.harborframework.com/datasets/icodeservice4u/efm-records) · [Prime Intellect Environments Hub](https://app.primeintellect.ai/dashboard/environments/icodeservice4u/efm-records)
- **Open-Source Formal Math & Scientific Theory Suites (`efmc` + Lean 4 + Mathlib 4):**
  - [Formal Math v0.1 (`45` tasks)](https://hub.harborframework.com/datasets/icodeservice4u/efm-formal-math-bin-v1) · [Formal Math v0.2 (`20` tasks)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-formal-math-bin-v2/latest/readme) · [Formal Math v0.3 (`20` tasks)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-formal-math-bin-v3/latest/readme) · [Physics Theory v0.1 (`10`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-physics-theory-bin-v1/latest/readme) · [Astrophysics Theory v0.1 (`10`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-astrophysics-theory-bin-v1/latest/readme) · [Chem-Theory v0.1 (`10`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-chem-theory-bin-v1/latest/readme) · [Chem-Theory v0.2 (`10`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-chem-theory-bin-v2/latest/readme) · [Mathlib-Leaner v0.1 (`10`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-mathlib-leaner-bin-v1/latest/readme) · [Mathlib-Leaner v0.2 (`10`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-mathlib-leaner-bin-v2/latest/readme)
- **Private 4K `Agentic-MME` Worlds, Bespoke Post-Training Sprints & Lab Environments:** DM [@Machinegodx](https://x.com/Machinegodx) on X or open an issue at [github.com/ICodeService4u/english-for-machines](https://github.com/ICodeService4u/english-for-machines).
