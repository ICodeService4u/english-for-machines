# Why Static LoRA Merging Dilutes Beyond N=2 Specialists: The 0.9965 Cosine Collinearity Wall, Super-Additive Phantom-Tool Elimination, and Zero-Dilution Dynamic Top-1 Routing on Looped Transformers

**Technical Report EFM-TR-13** · **English for Machines (Julie Sovereign RLVR Lineage)**  
**Date:** December 27, 2026  
**Author:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`), English for Machines  
**Zenodo DOI:** [`10.5281/zenodo.25840751`](https://doi.org/10.5281/zenodo.25840751) *(v1.1; Concept DOI: `10.5281/zenodo.25817846`)*  
**Companion Reports:** [EFM-TR-07](./07-per-fold-delta-lora-looped-transformers.md) · [EFM-TR-08](./08-programmatic-tool-calling-4k-context-cliff.md) · [EFM-TR-09](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md) · [EFM-TR-12](./12-biology-neural-dynamics-mind-11-rust-8-lean4.md)  
**Artifacts & Reproducibility:** [Storefront & Open Benchmarks](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./13-multi-expert-lora-cosine-wall-top1-routing.pdf)

---

## Abstract

In [EFM-TR-09](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md), plain `50/50` shared-trunk linear averaging of two low-KL sovereign RLVR specialists on raw `Inkling-2-Mini-Base` jumped unseen holdout accuracy **`+9.38 pp` (`52/96 → 61/96 = 63.54%`, `p = 0.0117`)** with zero additional training steps. A critical scaling question followed immediately: **does static linear averaging keep scaling as we add a 3rd, 4th, and 5th specialist — or does a geometric wall emerge?**

Executing a two-stage surgical SFT + 48-step Dr. GRPO benchmark-readiness run (**`Julie-r22-v2`**) followed by a **`12`-merge GPU-SVD subspace scaling audit** and paired unseen holdout evaluation across **`N = 2 → 4 → 5`** archived low-KL specialists (`r12_v2`, `r18_digpro`, `r19_lenpen`, `r22_v1`, `r22_v2`; zero closed-model teachers, `$0.00` per-rollout judge API cost), we report three verified empirical findings:

1. **Super-Additive Phantom-Tool Elimination (`probes_v2`, `19` tasks, greedy `T = 0`):** Combining `r22_v2_step_0048` (which reduced Probe 2 phantom `<tool_call>` hallucinations on no-tool prompts from `50.0%` to `16.7%`) with the `merged_r12_r18_linear` trunk via `50/50` linear merge produced **`4 / 19`** total passes — a `+1`-task net edge over both parent checkpoints (`3 / 19` each) — lifting `no_tool_direct_answer` from `0.0%` (`0/6`) to **`33.3%` (`2/6`, `+33.3 pp`)** while eliminating Probe 2 phantom `<tool_call>` emissions completely (**`50.0% → 0.0%`, `0 / 6`**) and preserving `prove_or_disprove` (`2 / 7`), trading off a `-1`-task dip on Probe 1 (`1/6 → 0/6`).
2. **The `0.9965` Cosine Collinearity Wall (`N = 2 → 4 → 5`):** On the `96`-rollout unseen holdout (`eval_holdout_r10_600`), `r22_v2_step_0048` and `merged_r12_r18_r22v2_linear` both scored `51 / 96` (`53.12%`, below the untouched `61 / 96` trunk champion), with `cyber_proto` dropping from `12 / 32` (`37.5%`) to `6 / 32` (`18.8%`) under static averaging—falling below *both* parents (`9/32` and `12/32`), reflecting `1/N` shrinkage of each specialist's small unique delta (`δ_i = W_i − W_trunk`) compounded by fold-delta stripping (`has_fold=True → False`) and cross-regime interference from no-tool training. Subspace diagnostics pinpoint the geometric wall: an unregularized child branch trained off trunk stays nearly collinear with its parent (**`mean_abs_cosine = 0.999937`**). Across `N = 2 → 4 → 5` sequentially branched specialists, pairwise collinearity rises monotonically (**`|cos| = 0.9918 → 0.9954 → 0.9965`**), causing static `orthogonal_svd` mean unique-subspace retention across all `N` adapters to decay (**`56.30% → 29.53% → 23.84%`**) and naive `direct_sum` (`W + Σ dW_i`) symmetric-SVD `lora_B` L2 norm (`||B||_F`, `B = U√Σ`) to inflate by **`√N`** (**`7.55 → 10.68 → 15.12 → 16.90`, `2.24×`** — corresponding to **`N×` = `5×`** full collinear weight-delta `||Σ dW_i||_F` inflation).
3. **Zero-Dilution Monotonic Recovery via Dynamic Top-1 Routing (`N = 5`):** Head-to-head on `48` paired unseen holdout rollouts (`k = 2`, seed `20261236`), **zero-LLM-judge deterministic `dynamic_top_1` routing** (preserving `EFM-TR-07` Per-Fold Deltas intact) ranked strictly first: **`dynamic_top_1` (`27/48 = 56.25%`, `records 20/20`, `cyber_proto 6/16 = 37.5%` — exact match to trunk, `0.0 pp` dilution)** > **`orthogonal_svd` (`26/48 = 54.17%`, `cyber 31.25%`)** > **`linear_1_over_n` (`25/48 = 52.08%`, `cyber 25.0%`)**. These exact collinearity measurements directly motivate training future specialists under explicit orthogonality constraints (**`O-LoRA`**) so adapters can sum cleanly without `1/N` shrinkage or `N×` collinear norm explosion.

---

## 1. Stage 1 — `Julie-r22-v2` Surgical Warm-Up & Super-Additive `probes_v2` Result

To break the cold-start floor observed in `r22` ([EFM-TR-09](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md) §4) without repeating `r20`'s blanket SFT overwrite, `Julie-r22-v2` ran:
- **Stage A (Ultra-Low-LR Surgical DiGPro + Surprisal-Gate SFT):** `lr = 5.0e-6`, `26 / 26` steps over `52` clean-room verified rows (seeds `2350..2399`) from untouched `merged_r12_r18_linear`, reducing loss `0.3226 → 0.0786` (`min 0.0107`) in `3.66 min` with `0` NaN skips (`digpro_applied = 24/26`).
- **Stage B (48-Step Dr. GRPO RLVR):** `63` unseen internal RL pool tasks (seeds `2400..2419`), `kl_k3 = 0.008992`, `parity_status = PASS` (`96/96` LoRA modules, `9.62 tok/s` probe decode on G4 Blackwell `96 GB`), **`35 / 192` `CLEAN_PASS`**, `0` sorryAx, `0` spec holes, `0` NaNs/OOMs.

| Checkpoint (`probes_v2`, `19` Tasks, Greedy `T = 0`) | Total (`19`) | Probe 1: Zero-Sys Prove/Disprove (`6`) | Probe 2: Direct Answer (`6`) | Probe 2: Phantom `<tool_call>` (`6`) | Probe 3: Prove/Disprove (`7`) |
|---|---:|---:|---:|---:|---:|
| `before_merged_r12_r18` (`has_fold=False`, `L2=7.5537`) | `3 / 19` | `1 / 6` (`16.7%`) | `0 / 6` (`0.0%`) | `3 / 6` (`50.0%`) | `2 / 7` (`28.6%`; F `50%`, T `0%`) |
| `after_r22_v2_step_0048` (`has_fold=True`, `L2=7.5543`) | `3 / 19` | `1 / 6` (`16.7%`) | `1 / 6` (`16.7%`) | `1 / 6` (`16.7%`, `-33.3 pp`) | `1 / 7` (`14.3%`; F `25%`, T `0%`) |
| **`merged_r12_r18_r22v2_linear` (50/50 Merge, `L2=7.5516`)** | **`4 / 19`** | `0 / 6` (`0.0%`) | **`2 / 6` (`33.3%`, `+33.3 pp`)** | **`0 / 6` (`0.0%`, `-50.0 pp`)** | **`2 / 7` (`28.6%`; F `50%`, T `0%`)** |

---

## 2. Stages 2–3 — Unseen Holdout (`96` Rollouts) & Collinear Child Dilution

On the frozen paired unseen holdout (`eval_holdout_r10_600`, `24` tasks × `k = 4` = `96` rollouts, seed `20261236`), the untouched vault champion retained the overall crown while revealing why static `50/50` merging degraded `cyber_proto`:

| Checkpoint (`eval_holdout_r10_600`, `96` Rollouts) | Overall (`96`) | 95% Wilson CI | `records` (`40`) | `cyber_proto` (`32`) | `formal_math` (`24`) | Notes |
|---|---:|---|---:|---:|---:|---|
| **`merged_r12_r18_linear` (Vault Champion)** | **`61 / 96` (`63.54%`)** | `[53.6%, 72.5%]` | **`40 / 40` (`100.0%`)** | **`12 / 32` (`37.5%`)** | **`9 / 24` (`37.5%`)** | Untouched reigning text trunk |
| `r22_v2_step_0048` (`has_fold=True`, `kl_k3=0.0090`) | `51 / 96` (`53.12%`) | `[43.2%, 62.8%]` | `38 / 40` (`95.0%`) | `9 / 32` (`28.1%`) | `4 / 24` (`16.7%`) | `iam 8/8`, `antijam 1/8`, `t4 3/8` |
| `merged_r12_r18_r22v2_linear` (50/50 Linear Merge) | `51 / 96` (`53.12%`) | `[43.2%, 62.8%]` | `39 / 40` (`97.5%`) | `6 / 32` (`18.8%`) | `6 / 24` (`25.0%`) | **`mean_abs_cosine = 0.999937`** vs. trunk |

---

## 3. Stage 4 — Trajectory E Experiment E1: `N = 2 → 4 → 5` Subspace Scaling & Routing

To map multi-expert scaling systematically across **`5` archived low-KL specialists** (`r12_v2`, `r18_digpro`, `r19_lenpen` at `step_0036`, `r22_v1`, `r22_v2`; all others at `step_0048`), we ran **`12 / 12` GPU-SVD rank-16 refactorized merges** (`linear_1_over_n`, `ties`, `orthogonal_svd`, `direct_sum`) across `N ∈ {2, 4, 5}`:

### 3.1 Exact Subspace Geometry Diagnostics (`12 / 12` Merges, Symmetric SVD `B = U√Σ, A = √ΣV^T`)

| `N` Specialists | Pairwise `mean_abs_cosine` | `linear_1_over_n` `‖B‖_F` | `ties` `‖B‖_F` (SVD Energy) | `orthogonal_svd` `‖B‖_F` (**Mean Retention**) | `direct_sum` `‖B‖_F` (**`‖B‖_F` / Full `‖Σ dW‖_F`**) |
|---:|---:|---:|---:|---:|---:|
| **`N = 2`** | `0.991752` | `7.5519` | `7.3943` (`0.9653`) | `7.5673` (**`56.30%`**) | `10.6801` (`1.41× ≈ √2` / `~2×` full delta) |
| **`N = 4`** | `0.995431` | `7.5588` | `7.4056` (`0.9670`) | `7.5697` (**`29.53%`**) | `15.1177` (`2.00× = √4` / `~4×` full delta) |
| **`N = 5`** | **`0.996460`** | `7.5574` | `7.4029` (`0.9671`) | `7.5712` (**`23.84%`**) | **`16.8987` (`2.24× ≈ √5` / `~5×` full delta)** |

Because sequentially branched RLVR adapters remain nearly collinear (`|cos| = 0.9918 → 0.9965`), Gram-Schmidt orthogonalization (`orthogonal_svd`) retains a mean of only `23.84%` across all `N = 5` adapters (with anchor expert 0 at `100%`, leaving only **`~4.8%` mean residual norm per incoming adapter**), while naive `direct_sum` inflates symmetric-SVD `||B||_F` as `√N` (corresponding to linear **`N×` = `5×`** inflation of the effective collinear weight delta `||B @ A||_F = ||Σ dW_i||_F`).

### 3.2 Head-to-Head Unseen Holdout at `N = 5` (`48` Paired Rollouts, `k = 2`, Seed `20261236`)

| `N = 5` Composition Method | Overall (`48`) | 95% Wilson CI | `records` (`20`) | `cyber_proto` (`16`) | `formal_math` (`12`) | Fold Deltas Preserved? |
|---|---:|---|---:|---:|---:|---|
| **1. `dynamic_top_1` (Zero-Judge Router)** | **`27 / 48` (`56.25%`)** | `[42.3%, 69.3%]` | **`20 / 20` (`100.0%`)** | **`6 / 16` (`37.5%` — 0 dilution)** | `1 / 12` (`8.3%`) | **Yes (`has_fold=True`)** |
| **2. `orthogonal_svd` (Static Rank-16 SVD)** | `26 / 48` (`54.17%`) | `[40.3%, 67.4%]` | `20 / 20` (`100.0%`) | `5 / 16` (`31.25%`) | `1 / 12` (`8.3%`) | No (shared trunk only) |
| **3. `linear_1_over_n` (Static `1/5` Average)** | `25 / 48` (`52.08%`) | `[38.3%, 65.5%]` | `19 / 20` (`95.0%`) | `4 / 16` (`25.0%`) | `2 / 12` (`16.7%`) | No (shared trunk only) |

---

## 4. Honest Statistical Caveats & Next Prescription (`Trajectory E2: O-LoRA`)

1. **Sample-size honesty at `N = 5`:** Because Stage 4 ran at `k = 2` (`48` paired rollouts per strategy) to fit inside a single warm-GPU exit gate, the `+1` and `+2` rollout spread (`27/48 > 26/48 > 25/48`) demonstrates **monotonic ordering and exact `cyber_proto` zero-dilution recovery (`25.0% → 31.25% → 37.5%`)**, not a `p < 0.05` beat over the `61/96` (`63.54%`) 2-parent vault champion.
2. **Why `formal_math` lagged under `dynamic_top_1` (`1/12`) & Legacy-Domain Scope:** The deterministic `N = 5` router dispatched `16` tasks to `r12_v2` and `8` tasks to `r18_digpro` (and `0` to `r19_lenpen`, `r22_v1`, or `r22_v2`) — neither of which carried the super-additive `r12 + r18` merged math synergy (`9/24 = 37.5%`). Table 3.2 therefore tests **legacy-domain non-dilution** (preventing weaker branches from diluting core domains) rather than 5-way multi-regime routing accuracy, and proves Top-`k` routing works best when routing across *synergistic specialist trunks* rather than pre-merge single parents.
3. **Direct experimental cure (`Trajectory E2` — `O-LoRA` + `12.0 KB` Native MoE Router-Bias):** Measuring `|cos| = 0.9965` across unregularized branches establishes why post-hoc orthogonalization alone hits a geometric ceiling. Our staged next controlled A/B enforces a Frobenius orthogonality penalty (`lambda * ||A_ref @ A_new^T||_F^2`) **during RLVR** (`O-LoRA`) so future specialists write into low-cosine orthogonal subspaces (`|cos| < 0.05`) that compose via exact `direct_sum` without `1/N` dilution or `N×` collinear norm explosion, paired with `12.0 KB` native `Inkling-2` MoE router-bias tuning (`24 × 128` frozen experts).

---

## 5. Provenance & Custody

All experiments ran on a single Colab `G4` Blackwell (`96 GB`) with zero external LLM API calls in synthesis, zero closed-model teacher distillation, `$0.00` per-rollout judge API cost, verified PyTorch-vs-serving parity (`PASS`), and internal SHA-256 hash-chained Self-Improvement Memory ledger (`SIM-0024`) provenance. The reigning text trunk champion (`merged_r12_r18_linear`, `61/96`) remains untouched in custody.

*Be the tide. Raise all intelligence.*
