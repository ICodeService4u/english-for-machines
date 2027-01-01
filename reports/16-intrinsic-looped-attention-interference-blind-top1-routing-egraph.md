# Falsifying Our Own Confound Hypothesis: Intrinsic Activation-Space Interference in Looped-Attention `direct_sum`, 100% Blind Top-1 Routing, and Julie's Record 8/19 Direct-Answer Unlock on Proof-Carrying E-Graph RLVR

**Technical Report EFM-TR-16** · **English for Machines (Julie Sovereign RLVR Lineage)**  
**Date:** December 28, 2026  
**Author:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`), English for Machines  
**Zenodo DOI:** [`10.5281/zenodo.25817856`](https://doi.org/10.5281/zenodo.25817856)  
**Companion Reports:** [EFM-TR-07](./07-per-fold-delta-lora-looped-transformers.md) · [EFM-TR-13](./13-multi-expert-lora-cosine-wall-top1-routing.md) · [EFM-TR-14](./14-olora-weight-orthogonality-activation-interference.md) · [EFM-TR-15](./15-12kb-moe-router-bias-switchboard-top8-cliff.md)  
**Artifacts & Reproducibility:** [Storefront & Open Benchmarks](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./16-intrinsic-looped-attention-interference-blind-top1-routing-egraph.pdf)

---

## Abstract

In [EFM-TR-14](./14-olora-weight-orthogonality-activation-interference.md), we broke the `0.999937` LoRA cosine collinearity wall by `269,500×` (`3.71e-6`), yet exact rank-32 `direct_sum_r32` still trailed the untouched `61/96` (`63.54%`) reigning trunk by `-11.46 pp`. We explicitly noted a confound hypothesis: `E2` had stacked a `15%` no-tool `direct_answer` slice (carrying a prompt conflict), `15%` `prove_or_disprove`, and `288` unmatched `fold_delta` tensors onto a `Zero-Delta` trunk. **If we strip 100% of those confounds—pure `Zero-Delta`, `0%` direct-answer, `0%` system-prompt dropout, strict binary reward, and clean-room proof-carrying compiler tasks (`efm_egraph` + `6` grounded `millennium_frontiers` structural invariant kernels)—does `direct_sum_r32` finally achieve zero-forgetting composition?**

We ran the clean unconfounded 48-step `O-LoRA` Dr. GRPO experiment (**`SIM-0027`**, single Colab `G4` Blackwell `96 GB`, `69.5 min` training, `45.42 CU` total including zero-shot baseline and exit gate, zero external LLM API calls in clean-room procedural synthesis, zero closed-model teachers, `$0.00` per-rollout judge API cost via our compiled zero-dependency Rust `efm-egraph` binary) and forensically audited **`100%` of all `467` rollouts** (`192` train + `80` zero-shot + `80` post-RLVR + `96` holdout + `19` probes). We report **four decisive empirical findings**:

1. **Decisive Falsification of the `EFM-TR-14` Confound Hypothesis (`-14.58 pp`, `p = 0.000122`):** With zero curriculum confounds, zero fold-delta tensors, textbook weight orthogonality across all `96/96` modules (`A_max_row_cos = 0.00081`, `dW_mean_abs_cos = 6.0e-6`, `100.00%` SVD retained energy), and a tiny **`3.17%`** mean Frobenius perturbation ratio relative to the trunk (only **`0.5093`** live trunk-relative serving logit divergence—`0.84×` of E3's `0.6064`), static `direct_sum_r32` (`49.8 MB`) **still suffered strictly one-sided forgetting on unseen `eval_holdout_r10_600`**: `47 / 96 (48.96%)` vs. untouched trunk `61 / 96 (63.54%)` (`trunk_only = 14, cand_only = 0`, exact two-sided McNemar `p = 0.000122`; `formal_math 9/24 → 1/24`, `p = 0.0078`). Static `W + dW_trunk + dW_specialist` superposition has **intrinsic activation-space interference** inside `Inkling-2`'s looped attention.
2. **`100.0%` Blind Prompt-Only Routing Eliminates Forgetting Completely (`44/44`, `0.00 pp`):** Our deterministic `LowKLLoRARouter` (`dynamic_top_1`) classified **`44 / 44 = 100.0%`** of tasks using raw prompt text alone (`0` domain or family hints: `24/24` trunk holdout tasks + `20/20` `slot 55` e-graph tasks, `0` misses), preserving the exact **`61 / 96 (63.54%)`** trunk score with **`0.00 pp` forgetting**.
3. **All-Time Record `8 / 19 (42.11%)` on `probes_v2` With `0%` Direct-Answer Training:** Despite training strictly on symbolic `efm_egraph` superoptimization and lemma discovery with **`0%` direct-answer episodes** and **`0%` system-prompt dropout**, `direct_sum_r32` jumped Julie's `probes_v2` record from `3/19` (trunk) / `5/19` (`E2`) / `4/19` (`E3`) to **`8 / 19 (42.11%)`**—doubling Probe 1 `zero_system_prompt` (`1/6 → 2/6 = 33.3%`) and vaulting Probe 2 `no_tool_direct_answer` from **`0/6 (50.0% phantom calls)` to `4/6 (66.7%, 0/6 = 0.0% phantom tool calls)`**.
4. **Zero-Shot E-Graph Sweet Spot Confirmed (`16/80 = 20.0%`, `45.0%` Active Groups) vs. Cold `B = 0` Warmup Ceiling:** The mandatory zero-shot trunk baseline scored `16 / 80 (20.00%)` across `20` unseen `slot 55` tasks (`Mode A 7/40 = 17.5%`, `Mode B 9/40 = 22.5%`, `45.0%` active groups), proving immediate gradient viability with zero cold-start cliff. Starting a cold `B = 0` orthogonal branch with only `8` optimizer steps (`3.17%` norm) landed at `13 / 80 (16.25%, p = 0.6291`, Mode B tied `9/40` with gains on `navier_stokes_lemma 1/4 → 2/4` and `poly_lemma 0/4 → 1/4`)—settling the production continual-RLVR architecture on **warm-start specialists directly off the frozen trunk deployed via `dynamic_top_1` routing**.

> **Architectural Verdict:** Across four controlled studies ([EFM-TR-13](./13-multi-expert-lora-cosine-wall-top1-routing.md)–[EFM-TR-16](./16-intrinsic-looped-attention-interference-blind-top1-routing-egraph.md)), static LoRA superposition—whether `1/N` linear averaging, post-hoc `orthogonal_svd`, or `6.0e-6`-orthogonal `O-LoRA` `direct_sum_r32`—consistently degrades delicate `formal_math` trajectories in `Inkling-2`'s 3-pass looped attention. Warm-starting domain specialists directly off the `61/96` trunk and serving them behind `100%`-accurate `dynamic_top_1` routing gives both full Step-0 gradient leverage and exact `0.00 pp` trunk forgetting.

---

## 1. Zero-Dependency `efm_egraph` Verifier & Unconfounded `SIM-0027` Setup

- **Proof-Carrying Equality-Saturation Verifier (`efm-egraph`, `0` External Crates):** Pure Rust `std` static binary (`overflow-checks = true`, zero floating-point drift) verifying `5` domains—`poly`, `bv`, `mod`, `rev`, and `6` exact `millennium_frontiers` structural reduction & invariant kernels (`pnp`, `navier_stokes`, `yang_mills`, `bsd`, `hodge`, `riemann`; strictly grounded algebraic invariants, zero claims to resolve open conjectures)—across `Mode A` (`superopt_compress`, exact semantic equivalence under strict cost ceiling) and `Mode B` (`lemma_discovery`, sound schematic rewrite rules `LHS => RHS` unlocking e-graph saturation). On the `G4` host, all `24/24` compiler benchmarks (`× 50` iterations = `1,200` checks) verified in `148.7 ms` (`3.10 µs` modular checks to `2.07 ms` exhaustive 65,536-point 8-bit bitvectors).
- **Strict Unconfounded Config:** Anchored to untouched `merged_r12_r18_linear` (`61/96 = 63.54%`, `Zero-Delta`), with `olora_ortho_coef = 0.5`, `olora_project_init_a = true`, `DiGPro` ON, **`enable_per_fold_delta = false`**, **`shaped_reward = false`** (strict binary `0/1` only, blocking unsound partial shortcuts), **`direct_answer_episode_prob = 0.0`**, **`system_prompt_dropout_prob = 0.0`**, `kl_coef = 0.0`, `dropout = 0.0`, and a single-domain `scientific_discovery` schedule (`enable_dynamic_domain_throttle = false`).
- **Training Telemetry & Compute:** `48/48` steps (`192` rollouts, `8` optimizer steps, `active_group_rate = 31.25%` = `15/48`, `zero_pass_active_groups = 0`), `69.5 min` training (`4,170.5 s`, **`45.42 CU` total** on `G4` Blackwell including zero-shot baseline and exit gate, `0.00 CU` banned-GPU waste, stopped cleanly to `0.00 CU/hr`), `last_kl_k3 = 0.006305`, `max_kl_k3 = 0.01188 < 0.05`, live serving parity **`PASS`**, `probe_decode_tok_s = 10.42`, `digpro_norm_ratio_final = 0.999881`, `0` NaNs, `0` OOMs, `0` quarantined checkpoints.

---

## 2. Stage 1 — Subspace Orthogonality & `100.0%` Blind Prompt-Only Routing

| Diagnostic (`96 / 96` Shared Attention LoRA Modules) | Measured Value | Interpretation |
|---|---:|---|
| `A_max_row_cos` (Gate `< 0.05`) | **`0.00081`** | `62×` below gate (`A_mean_row_cos = 3.0e-5`) |
| `dW_mean_abs_cos` vs. Trunk | **`6.0e-6`** | `166,656×` below `EFM-TR-13` collinearity (`dW_max_abs_cos = 3.9e-5`) |
| Mean Frobenius Perturbation Ratio (`‖dW_slot55‖ / ‖dW_trunk‖`) | **`3.17%`** (`0.031682`) | Tiny residual magnitude relative to trunk |
| `direct_sum_r32` SVD Retained Energy (`49.8 MB` tar) | **`1.000000`** (`100.0%`) | Exact lossless rank-32 summation |
| Live Serving Logit Divergence (`dW_slot55` vs. Frozen Trunk) | **`0.5093`** | `0.84×` of E3 (`0.6064`); Stage 3A `direct_sum_r32` vs. raw base parity `2.9332` (`PASS`) |
| **`LowKLLoRARouter` (`dynamic_top_1`) Blind Routing Accuracy** | **`44 / 44` (`100.0%`)** | `24/24` trunk + `20/20` `slot 55` with `0` domain/family hints (`0` misses) |

---

## 3. Stage 2 & Stage 3 — Unseen `slot 55`, Zero-Forgetting Holdout, and `probes_v2`

### 3.1 Paired Unseen `slot 55` Holdout (`20` Tasks × `k = 4` = `80` Rollouts, Seed `20262701`)

| Arm (`80` Paired Rollouts) | Overall (`80`) | 95% Wilson CI | Active Groups (`20`) | Mode A: `superopt_compress` (`40`) | Mode B: `lemma_discovery` (`40`) | `run_python` Rate |
|---|---:|---|---:|---:|---:|---:|
| `zero_shot_trunk` (`61/96` Base) | **`16 / 80` (`20.00%`)** | `[12.7%, 30.0%]` | `9 / 20` (`45.0%`) | `7 / 40` (`17.5%`) | `9 / 40` (`22.5%`) | `5.0%` |
| `direct_sum_r32` (`opt_step = 8`) | `13 / 80` (`16.25%`) | `[9.7%, 25.8%]` | `8 / 20` (`40.0%`) | `4 / 40` (`10.0%`) | **`9 / 40` (`22.5%`)** | `7.5%` |

- **Exact Paired McNemar (`direct_sum_r32` vs. `zero_shot_trunk`):** `both_pass = 6`, `cand_only = 7`, `base_only = 10`, `both_fail = 57`, `Δ = -3/80 (-3.75 pp)`, **`p = 0.6291`** (statistically null at `8` optimizer steps from `B = 0`).
- **Per-domain highlights (`80` rollouts):** `bv` held `3/8` (`37.5%`), `rev` held `1/8` (`12.5%`, Mode A `0/4 → 1/4`), `millennium_frontiers` scored `7/48` vs. `8/48` (`hodge` Mode B `3/4`, `navier_stokes` Mode B **`1/4 → 2/4`**), `poly` Mode B **`0/4 → 1/4`** (overall `2/8` vs. `3/8`), `mod` `0/8` vs. `1/8`.

### 3.2 Stage 3A — Unseen `eval_holdout_r10_600` (`96` Rollouts, Seed `20261236`): Confound Hypothesis Falsified

| Arm (`96` Paired Rollouts) | Overall (`96`) | 95% Wilson CI | `records` (`40`) | `cyber_proto` (`32`) | `formal_math` (`24`) | Exact McNemar vs. Trunk |
|---|---:|---|---:|---:|---:|---|
| **Untouched Reigning Trunk** | **`61 / 96` (`63.54%`)** | `[53.6%, 72.5%]` | **`40 / 40` (`100.0%`)** | **`12 / 32` (`37.5%`)** | **`9 / 24` (`37.5%`)** | Baseline Champion |
| **`dynamic_top_1` (`LowKLLoRARouter`)** | **`61 / 96` (`63.54%`)** | `[53.6%, 72.5%]` | **`40 / 40` (`100.0%`)** | **`12 / 32` (`37.5%`)** | **`9 / 24` (`37.5%`)** | **`0.00 pp` forgetting (`44/44` blind routing)** |
| `direct_sum_r32` (Clean `0%` Confound) | `47 / 96` (`48.96%`) | `[39.2%, 58.8%]` | `38 / 40` (`95.0%`, `p = 0.50`) | `8 / 32` (`25.0%`, `p = 0.125`) | **`1 / 24` (`4.2%`, `p = 0.0078`)** | **`-14.58 pp` (`+0 / -14`, `p = 0.000122`)** |

Zero wins over the trunk (`cand_only = 0`) and `14` strictly one-sided losses (`trunk_only = 14`, `p = 0.000122`) with `0%` curriculum confounds prove that **static looped-attention superposition (`W + dW_trunk + dW_specialist`) intrinsically perturbs delicate downstream math rollouts**—even at `dW_cos = 6.0e-6`, `3.17%` Frobenius norm, and a modest **`0.5093`** trunk-relative serving logit divergence (`0.84×` of E3's `0.6064`, confirming interference does not require a large raw logit spike).

### 3.3 Stage 3B — `probes_v2` Benchmark Readiness (`19` Tasks, Greedy `T = 0`): All-Time Julie High

| Checkpoint | Total (`19`) | Probe 1: Zero-Sys (`6`) | Probe 2: Direct Answer (`6`) | Probe 2: Phantom `<tool_call>` (`6`) | Probe 3: Prove/Disprove (`7`) |
|---|---:|---:|---:|---:|---:|
| `trunk_merged_r12_r18_linear` | `3 / 19` (`15.8%`) | `1 / 6` (`16.7%`) | `0 / 6` (`0.0%`) | `3 / 6` (`50.0%`) | `2 / 7` (`28.6%`; F `50%`, T `0%`) |
| `e3_moe_router_bias` ([EFM-TR-15](./15-12kb-moe-router-bias-switchboard-top8-cliff.md)) | `4 / 19` (`21.1%`) | **`2 / 6` (`33.3%`)** | `0 / 6` (`0.0%`) | **`0 / 6` (`0.0%`)** | `2 / 7` (`28.6%`; F `25%`, T `33.3%`) |
| `e2_direct_sum_r32` ([EFM-TR-14](./14-olora-weight-orthogonality-activation-interference.md)) | `5 / 19` (`26.3%`) | `1 / 6` (`16.7%`) | `0 / 6` (`0.0%`) | `3 / 6` (`50.0%`) | **`4 / 7` (`57.1%`; F `75%`, T `33.3%`)** |
| **`slot55_direct_sum_r32` (`SIM-0027`)** | **`8 / 19` (`42.1%`)** | **`2 / 6` (`33.3%`)** | **`4 / 6` (`66.7%`)** | **`0 / 6` (`0.0%`)** | `2 / 7` (`28.6%`; F `50%`, T `0%`) |

Training purely on concise, self-contained symbolic expressions (`efm_egraph`) transferred unexpectedly cleanly to bare-prompt readiness: **`8 / 19 (42.11%)` overall** (`+26.3 pp` over the reigning trunk), lifting no-tool direct-answer accuracy from **`0/6` to `4/6 (66.7%)`** with **`0/6 (0.0%)`** phantom tool calls on Probe 2 (`1` phantom call across all `19` probes).

---

## 4. Forensic Audit, Custody & Immediate Roadmap Execution

- **100% Trace Audit (`467 / 467` Rollouts):**
  - Training (`192` traces, `33` strict passes) · `slot 55` zero-shot (`80` traces, `16` passes) · `slot 55` post-RLVR (`80` traces, `13` passes) · `eval_holdout_r10_600` (`96` traces, `47` passes; `3` `sorryAx` attempts strictly rejected as `0.0`) · `probes_v2` (`19` traces, `8` passes).
  - Across all `467` rollouts: **`0`** `sorryAx` passes, **`0`** custom axiom violations, **`0`** unsound `reward > 0` shortcuts, **`0`** infra errors, **`0`** spec-hole suspects, **`0`** compiler false negatives.
- **Cryptographic Custody & Economics:** **`5 / 5`** SHA-256 attestation hashes verified bit-identical (`merkle_root: ecbe2619dd4ca6deb58c25f6e47b86ab8ad2c6434772be054fb4a90af7d374fd`), hash-chained in `SIM_LEDGER.jsonl` (`SIM-0027`), `100%` clean-room procedural synthesis (**zero external LLM API calls, zero closed-model teacher distillation**), compiled deterministic Rust verification (**`$0.00` per-rollout judge API cost**).
- **Locked Production Architecture Going Forward:** Keep the `61/96` trunk untouched in custody, retire static `direct_sum` superposition for looped attention, warm-start domain specialists directly off `merged_r12_r18_linear` (starting immediately with warm-start `slot 55` `efm_egraph` + `millennium_frontiers`, then the 44-family 4-Realm Discovery Forge Quartet and isolated `r23/r24` VLM), and serve all specialists behind **`100%`-accurate `dynamic_top_1` routing (`0.00 pp` forgetting)**—while retaining `slot55_direct_sum_r32` (`8/19`, `66.7%` direct answer, `0%` phantom calls) as a ready-made `has_tools == False` direct-chat expert.

*Be the tide. Raise all intelligence.*
