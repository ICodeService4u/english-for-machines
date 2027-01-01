# Weight-Space Orthogonality Does Not Guarantee Activation-Space Non-Interference: Breaking the 0.9999 LoRA Cosine Wall by 269,500×, Exact Rank-32 Direct-Sum (+36.46 pp Over 50/50 Merging), and Honest Gate 4 Rejection on Looped Transformers

**Technical Report EFM-TR-14** · **English for Machines (Julie Sovereign RLVR Lineage)**  
**Date:** December 27, 2026  
**Author:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`), English for Machines  
**Zenodo DOI:** [`10.5281/zenodo.25817850`](https://doi.org/10.5281/zenodo.25817850)  
**Companion Reports:** [EFM-TR-07](./07-per-fold-delta-lora-looped-transformers.md) · [EFM-TR-09](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md) · [EFM-TR-13](./13-multi-expert-lora-cosine-wall-top1-routing.md)  
**Artifacts & Reproducibility:** [Storefront & Open Benchmarks](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./14-olora-weight-orthogonality-activation-interference.pdf)

---

## Abstract

In [EFM-TR-13](./13-multi-expert-lora-cosine-wall-top1-routing.md), we documented a geometric ceiling in continual low-KL RLVR on `thinkingmachines/Inkling-2-Mini-Base`: unregularized child LoRA branches trained off a shared trunk stay nearly collinear with their parent (**`dW_mean_abs_cos = 0.999937`**), driving pairwise collinearity to **`0.996460`** across `N = 5` specialists and collapsing post-hoc `orthogonal_svd` retention to `23.84%`. The immediate hypothesis was clean: **if we enforce orthogonal LoRA subspaces during RLVR (`O-LoRA`) and combine adapters via exact rank-32 `direct_sum` (`W + dW_trunk + dW_olora`, zero `1/N` shrinkage), do we eliminate dilution and beat the reigning `61/96` (`63.54%`) text trunk champion?**

We executed the controlled 48-step single-GPU `O-LoRA` Dr. GRPO experiment (**`Trajectory E2`**, `olora_ortho_coef = 0.5`, Step-0 orthogonal `A` projection, frozen reigning trunk anchor, zero closed-model teachers, zero external LLM API calls in synthesis, `$0.00` per-rollout judge API cost) and audited **`100%`** of both training (`192` traces) and Gate 4 exit-gate (`288` traces across `3` evaluated holdout arms) rollouts. We report **four verified findings**—three major mechanism confirmations and one decisive honest Gate 4 rejection:

1. **269,500× Weight-Space Cosine Collapse (`3.71e-6` vs. `0.999937`):** Across all `96` shared attention LoRA modules, `O-LoRA` crushed weight-space cosine overlap against the reigning trunk from `0.999937` down to **`3.71e-6`** (`A_max_row_cos = 0.000404`, `124×` below our `0.05` gate; `≤ 1.80e-5` against all archived legacy specialists `r12_v2`, `r19_lenpen`, and `r22_v2`), achieving **`100.00%`** orthogonal retention and **`100.00%`** SVD retained energy in exact rank-32 `direct_sum_r32` (`lora_alpha = 64`, relative reconstruction error `2.50e-7`, `‖B‖_F = 7.6579` vs. trunk `7.5537` — zero collinear norm explosion).
2. **Exact Rank-32 `direct_sum` Eliminates Orthogonal `1/N` Dilution (`+36.46 pp`, `p = 7.88e-8`):** On paired unseen `eval_holdout_r10_600` (`k = 4`, `96` rollouts per arm, seed `20261236`), naive `linear_50_50` averaging halved the orthogonal trunk's effective delta (`0.5×` `‖dW‖_F`, scaling symmetric-SVD `‖B‖_F` by `1/√2 = 0.7071`: `7.5537 → 5.3414`) and catastrophically collapsed `records` from `40/40` (`100.0%`) to **`5/40` (`12.5%`, `-87.5 pp`)**, landing at `15/96` (`15.62%`). Exact rank-32 `direct_sum_r32` completely prevented that collapse, scoring **`50/96` (`52.08%`, `+36.46 pp` over `linear_50_50`, exact McNemar `p = 7.88e-8`; `records 39/40 = 97.50%`, `+85.0 pp` over `50/50`)** and beating `olora_standalone` (`5/96 = 5.21%`) by **`+46.88 pp` (`p = 4.36e-12`)**.
3. **Doubled Probe 3 Anti-Sycophancy (`2/7 → 4/7 = 57.14%`):** On `probes_v2` (`19` tasks, greedy `T = 0`), `direct_sum_r32` doubled the reigning trunk on `prove_or_disprove` (`28.57% → 57.14%`, `+28.57 pp`), lifting false-claim counterexample accuracy from `50.0%` to **`75.0%`** and delivering **Julie's first-ever true-claim proof pass on Probe 3 (`0.0% → 33.33%`)**.
4. **Honest Gate 4 Verdict (`AB_REJECTED` for Trunk Replacement) — Weight-Space Orthogonality ≠ Activation-Space Non-Interference:** Despite near-zero weight-space overlap (`3.71e-6`), `direct_sum_r32` (`50/96 = 52.08%`) trailed the untouched reigning trunk (`61/96 = 63.54%`) by **`-11.46 pp` (`p = 0.000977`)**, losing `cyber_proto` (`12/32 → 7/32`) and `formal_math` (`9/24 → 4/24`). Trace forensics expose the exact cause: superimposing `dW_olora` (trained on a curriculum containing `15%` no-tool `direct_answer` + `15%` `prove_or_disprove`, plus `288` unmatched `EFM-TR-07` `fold_delta` tensors bolted onto a `Zero-Delta` trunk) suppressed `run_python` tool invocations on `cyber_proto + formal_math` from **`11/56` down to `5/56`**. The reigning trunk (`61/96`) stays untouched in custody, and this finding directly prescribes steering `Inkling-2`'s `128` frozen MoE experts via **`12.0 KB` native MoE router-bias tuning (`Trajectory E3`)** directly on top of the frozen trunk.

> **Experimental Scope Clarification:** This report cleanly establishes the **geometry and interference mechanism**—breaking the `0.9999` cosine wall by `269,500×`, eliminating orthogonal `1/N` dilution via exact rank-32 `direct_sum` (`+36.46 pp`), and demonstrating activation-space tool suppression across conflicting curricula. Because E2 stacked three confounds on top of `O-LoRA`—a mixed no-tool/`prove_or_disprove` curriculum inside a tool-using adapter (compounded by a `direct_answer` prompt conflict discovered and fixed afterward), `288` unmatched `fold_delta` tensors on a `Zero-Delta` trunk, and only `10` optimizer steps (`‖B‖_F = 0.0795`)—the `50/96` holdout score is **not** a clean capability-ceiling measurement of `O-LoRA`. A clean, unconfounded `O-LoRA + direct_sum` performance comparison (matched `Zero-Delta`, isolated tool-using curriculum, `35–50` optimizer steps) is deferred to follow-up work after `Trajectory E3`.

---

## 1. Experimental Setup & Training Health

- **Base & Frozen Anchor:** `thinkingmachines/Inkling-2-Mini-Base` (128-expert top-8 looped MoE) anchored to untouched reigning text trunk champion `merged_r12_r18_linear` (`r = 16`, `lora_alpha = 32`, `‖B‖_F = 7.5537`, `0` fold-delta tensors, `61/96 = 63.54%` on `eval_holdout_r10_600`).
- **O-LoRA Objective & Geometry:** Rank-16 trainable attention adapter (`q,k,v,o` across all `24` layers = `96` modules) + `EFM-TR-07` Per-Fold Delta (`fold_r = 8`, `fold_alpha = 16`, `288` tensors across layers `6..17`, `3` loop passes), initialized with **`B = 0`** and Step-0 orthogonal projection of `A` against the frozen trunk (`olora_project_init_a = true`), regularized each optimizer step by Frobenius penalty `λ · Σ ‖A_ref @ A_new^T‖_F^2` (`olora_ortho_coef = 0.5`).
- **Curriculum & Compute:** `48` Dr. GRPO RLVR steps (`192` rollouts, `10` optimizer steps, `active_group_rate = 41.67%`) over `60` fresh unseen `INTERNAL_RL_POOL` tasks (seeds `2500..2519`, including `15%` no-tool `direct_answer` and `15%` `prove_or_disprove`) on a single Colab `G4` Blackwell (`96 GB`, `108 min` training).
- **Training Telemetry & Parity:** `kl_k3 = 0.007117` (max `0.018036 < 0.05`), live PyTorch-vs-serving parity **`PASS`** (`96/96` modules active, `base_diff = 0.00e+0`, `on_diff = 0.00e+0`), probe decode **`9.26 tok/s`**, `syntax_parse_error_rate = 0.0%`, `truncated_tool_call_rate = 2.08%`, `0` NaNs, `0` OOMs, `0` quarantined checkpoints.

---

## 2. Subspace Orthogonality Proof (`96` Shared LoRA Modules)

Comparing `step_0048` (`O-LoRA` residual: `‖B‖_F = 0.079541`, `fold_b_l2 = 0.068762`) against the frozen reigning trunk and three archived legacy specialists from [EFM-TR-13](./13-multi-expert-lora-cosine-wall-top1-routing.md) confirms that in-training Frobenius orthogonality completely eliminates weight-space collinearity:

| Reference Adapter | Reference `‖B‖_F` | `A_max_row_cos` (Gate `< 0.05`) | `A_mean_abs_cos` | `dW_mean_abs_cos` | `dW_max_abs_cos` | `O-LoRA` Orthogonal Retention |
|---|---:|---:|---:|---:|---:|---:|
| **`trunk_merged_r12_r18_linear`** | `7.5537` | **`0.000404`** (`124×` below gate) | `2.05e-5` | **`3.71e-6`** (`269,500×` drop) | `1.96e-5` | **`100.00%`** |
| `r12_v2_step_0048` | `3.2886` | `0.001284` | `1.43e-4` | `1.32e-5` | `1.38e-4` | **`100.00%`** |
| `r19_lenpen_step_0036` | `3.3210` | `0.001546` | `1.81e-4` | `1.80e-5` | `1.33e-4` | **`100.00%`** |
| `r22_v2_step_0048` | `7.5543` | `0.001793` | `2.29e-4` | `1.10e-5` | `5.30e-5` | **`100.00%`** |

### Exact Rank-32 Direct-Sum vs. Rank-16 Linear Averaging Geometry

| Composed Adapter | Rank / Alpha | `‖B‖_F` (`96` Shared Modules) | Fold-Delta `‖B‖_F` (`144` B Tensors) | SVD Retained Energy | Geometric Behavior |
|---|---:|---:|---:|---:|---|
| `trunk_merged_r12_r18_linear` | `r=16 / α=32` | `7.5537` | `0.0000` (`0` tensors) | `1.000000` | Untouched Zero-Delta baseline |
| `olora_step_0048` (residual alone) | `r=16 / α=32` | `0.0795` | `0.0688` (`144` tensors) | `1.000000` | `1.05%` of trunk attention norm |
| **`direct_sum_r32` (`W + dW_t + dW_o`)** | **`r=32 / α=64`** | **`7.6579`** (`+1.38%`) | `0.0688` (`144` tensors) | **`1.000000`** (`rel err 2.50e-7`) | Exact lossless sum; zero norm explosion |
| `linear_50_50` (`0.5·dW_t + 0.5·dW_o`) | `r=16 / α=32` | **`5.3414`** (`-29.3%`) | `0.0344` (`144` tensors) | `0.999349` | Halves orthogonal trunk effective scale |

---

## 3. Gate 4 Exit Evaluation — `probes_v2` & 6-Arm Unseen Holdout (`96` Rollouts / Arm)

### 3.1 `probes_v2` (`19` Tasks, Greedy `T = 0`)

| Checkpoint | Total (`19`) | Probe 1: Zero-Sys (`6`) | Probe 2: Direct Answer (`6`) | Probe 2: Phantom `<tool_call>` (`6`) | Probe 3: Prove/Disprove (`7`) |
|---|---:|---:|---:|---:|---:|
| `before_merged_r12_r18` (Trunk) | `3 / 19` | `1 / 6` (`16.7%`) | `0 / 6` (`0.0%`) | `3 / 6` (`50.0%`) | `2 / 7` (`28.6%`; F `50.0%`, T `0.0%`) |
| **`e2_direct_sum_r32`** | **`5 / 19`** | `1 / 6` (`16.7%`) | `0 / 6` (`0.0%`) | `3 / 6` (`50.0%`) | **`4 / 7` (`57.1%`, `+28.6 pp`; F `75.0%`, T `33.3%`)** |

`e2_direct_sum_r32` reached a new best **`5 / 19`** total on `probes_v2`, doubling Probe 3 anti-sycophancy and recording Julie's first-ever true-claim proof pass on Probe 3 (`0/3 → 1/3`). *(A prompt-level system-vs-user instruction conflict on Probe 2 was diagnosed during exit auditing and fixed separately for future rounds.)*

### 3.2 Paired Unseen `eval_holdout_r10_600` (`24` Tasks × `k = 4` = `96` Rollouts / Arm, Seed `20261236`)

| Arm (`96` Paired Rollouts) | Overall (`96`) | 95% Wilson CI | `records` (`40`) | `cyber_proto` (`32`) | `formal_math` (`24`) | `Δ` vs. Trunk (Exact McNemar `p`) |
|---|---:|---|---:|---:|---:|---|
| **1. `trunk_merged_r12_r18_linear`** | **`61 / 96` (`63.54%`)** | `[53.6%, 72.5%]` | **`40 / 40` (`100.0%`)** | **`12 / 32` (`37.5%`)** | **`9 / 24` (`37.5%`)** | Baseline Champion (untouched) |
| **2. `dynamic_top_1` (trunk/rec + `direct_sum`/cyb+m)** | `51 / 96` (`53.12%`) | `[43.2%, 62.8%]` | **`40 / 40` (`100.0%`)** | `7 / 32` (`21.9%`) | `4 / 24` (`16.7%`) | `-10.42 pp` (`p = 0.00195`) |
| **3. `direct_sum_r32` (`W + dW_t + dW_o`)** | **`50 / 96` (`52.08%`)** | `[42.2%, 61.8%]` | **`39 / 40` (`97.5%`)** | `7 / 32` (`21.9%`) | `4 / 24` (`16.7%`) | `-11.46 pp` (`p = 0.000977`); **`+36.46 pp` vs. `50/50` (`p = 7.88e-8`)** |
| **4. `dynamic_top_1` (trunk/rec + `solo`/cyb+m)** | `43 / 96` (`44.79%`) | `[35.2%, 54.7%]` | **`40 / 40` (`100.0%`)** | `2 / 32` (`6.2%`) | `1 / 24` (`4.2%`) | `-18.75 pp` (`p = 4.01e-5`) |
| **5. `linear_50_50` (Rank-16 50/50 Avg)** | `15 / 96` (`15.62%`) | `[9.7%, 24.2%]` | **`5 / 40` (`12.5%`)** | `6 / 32` (`18.8%`) | `4 / 24` (`16.7%`) | `-47.92 pp` (`p = 3.80e-11`); `4` unique wins over trunk |
| **6. `olora_standalone` (`step_0048` residual)** | `5 / 96` (`5.21%`) | `[2.2%, 11.6%]` | `2 / 40` (`5.0%`) | `2 / 32` (`6.2%`) | `1 / 24` (`4.2%`) | `-58.33 pp` (`p = 4.09e-16`); `1` unique win (`t4_extremal`) |

**Unique-Win Proof:** Even while scoring lower overall, `linear_50_50` scored **`4` unique rollout wins that the reigning trunk missed** (`cyber_antijam_slot_schedule`, `cyber_bft_quorum_slashing`, and two `math_shannon_t4_extremal` rollouts), and `olora_standalone` scored **`1` unique win** on `math_shannon_t4_extremal` — confirming the orthogonal branch learned genuine new solution trajectories.

---

## 4. Root-Cause Dissection: Why `3.71e-6` Weight Orthogonality Still Lost `11` Rollouts

Three interacting confounds explain why `direct_sum_r32` crushed `linear_50_50` by **`+36.46 pp`** yet still trailed the untouched `61/96` trunk by **`-11.46 pp`**—and why E2's holdout score should be read as an **interference-mechanism diagnostic rather than an unconfounded `O-LoRA` performance ceiling**:

1. **Weight-Space Orthogonality (`A_ref @ A_new^T ≈ 0`) ≠ Activation-Space Non-Interference:** Even when two low-rank weight matrices are orthogonal to `3.71e-6`, their outputs still add linearly inside the shared residual stream (`h' = h + dW_trunk(h) + dW_olora(h)`). Because `dW_olora` was trained on a mixed pool containing **`15%` no-tool `direct_answer`** and **`15%` `prove_or_disprove`** tasks—which explicitly penalize tool invocation—superimposing `dW_olora` shifted downstream tool-calling logits and suppressed `run_python` usage on `cyber_proto + formal_math` from **`11 / 56`** down to **`5 / 56`** (`cyber_proto 2/32 = 6.25%`, `formal_math 3/24 = 12.5%`).
2. **Unmatched `EFM-TR-07` `fold_delta` on a Zero-Delta Trunk:** The reigning `61/96` trunk carries `0` fold-delta tensors (`fold_b_l2 = 0.0`), whereas `direct_sum_r32` injected **`288` newly trained `fold_delta` tensors (`fold_b_l2 = 0.0688`)** across recurrent layers `6..17`—nearly matching `O-LoRA`'s entire shared attention norm (`0.0795`). Consistent with [EFM-TR-07](./07-per-fold-delta-lora-looped-transformers.md), uncalibrated loop-fold deltas strongly steer multi-turn tool behavior even at small Frobenius norm.
3. **`95×` Attention Norm Asymmetry (`0.0795` vs. `7.5537`):** Starting from `B = 0` inside an orthogonal complement and taking only **`10` optimizer steps** (`48` tasks) left `olora_standalone` at `‖B‖_F = 0.0795` (`5/96 = 5.21%` alone)—explaining both why `linear_50_50` halved the trunk's effective `‖dW‖_F` (scaling symmetric-SVD `‖B‖_F` by `1/√2`: `7.55 → 5.34`, collapsing `records` `-87.5 pp`) and why a `1%`-norm orthogonal branch could not add enough fresh `cyber`/`math` capacity to offset its no-tool suppression.

### Engineering Prescription (`Trajectory E3` & Future `O-LoRA` Specialists)

1. **Next Experiment (`Trajectory E3` — Native `Inkling-2` MoE Router-Bias Tuning, `12.0 KB`):** Rather than stacking on E2, run `3,072` fp32 router-logit biases (`24 × 128` frozen experts) **directly on top of the untouched `61/96` reigning trunk** to test whether domain-specific expert routing breaks the `61/96` ceiling without perturbing attention tool-calling dynamics.
2. **Future `O-LoRA` Specialists (e.g., `efm_egraph` Proof-Carrying Compiler & 4-Realm Science):** Keep `O-LoRA` + exact `direct_sum` (now proven `+36.46 pp` over `50/50` averaging), but (a) match `Zero-Delta` geometry when branching off a `Zero-Delta` trunk, (b) keep no-tool curricula isolated from tool-heavy coding/math specialists to avoid activation-space tool suppression, and (c) budget `35–50` optimizer steps for `B = 0` orthogonal branches so `‖B‖_F` reaches meaningful specialist scale (`~1.5–3.0`).

---

## 5. Forensic Audit, Provenance & Custody

- **Training Audit (`192 / 192` traces):** `43` `CLEAN_PASS`, `0` `SPEC_HOLE_SUSPECT`, `0` `API_STALL_RERUN`, `0` `CONTEXT_LIMIT`, `0` `FORMAT_FAIL`, `0` `INFRA_ERROR`, `0` `sorryAx` / non-standard axiom violations (`1 / 192` = `0.52%` trivial-guard `EFM0209` compiler false negative identified during early auditing and patched immediately in the verifier codebase).
- **Gate 4 Exit-Gate Audit (`288 / 288` newly executed holdout traces across `direct_sum_r32`, `linear_50_50`, and `olora_standalone`; trunk reused from vault and `dynamic_top_1` deterministically composed):** **`0`** `sorry`/`admit` in passes, **`0`** custom axioms, **`0`** compiler false negatives, **`5 / 5`** SHA-256 attestation hashes verified.
- **Zero Contamination & Economics:** `100%` clean-room procedural synthesis (**zero external LLM API calls, zero closed-model teacher distillation**), compiled deterministic Rust & Lean 4 verification (**`$0.00` per-rollout judge API cost**), hash-chained in our internal Self-Improvement Memory ledger (`SIM-0025`). The reigning `61/96` text trunk champion remains untouched in custody.

*Be the tide. Raise all intelligence.*
