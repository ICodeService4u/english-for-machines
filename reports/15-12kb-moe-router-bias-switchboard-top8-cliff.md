# Twelve Kilobytes Moves a 128-Expert Looped MoE: Native Router-Bias RLVR Doubles Zero-System-Prompt Accuracy, Eliminates Phantom Tool Calls, and Exposes the Top-8 Expert Boundary Cliff

**Technical Report EFM-TR-15** · **English for Machines (Julie Sovereign RLVR Lineage)**  
**Date:** December 28, 2026  
**Author:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`), English for Machines  
**Zenodo DOI:** [`10.5281/zenodo.25817852`](https://doi.org/10.5281/zenodo.25817852)  
**Companion Reports:** [EFM-TR-07](./07-per-fold-delta-lora-looped-transformers.md) · [EFM-TR-09](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md) · [EFM-TR-13](./13-multi-expert-lora-cosine-wall-top1-routing.md) · [EFM-TR-14](./14-olora-weight-orthogonality-activation-interference.md)  
**Artifacts & Reproducibility:** [Storefront & Open Benchmarks](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./15-12kb-moe-router-bias-switchboard-top8-cliff.pdf)

---

## Abstract

In [EFM-TR-14](./14-olora-weight-orthogonality-activation-interference.md), we showed that weight-space orthogonality (`dW_mean_abs_cos = 3.71e-6`) does not prevent activation-space interference when residual attention LoRA deltas sum inside the shared residual stream. That finding raised a cleaner architectural question for `thinkingmachines/Inkling-2-Mini-Base` (a 24-layer, 128-expert top-8 looped Mixture-of-Experts model): **what happens if we freeze 100% of attention LoRA weights bit-for-bit and train ONLY `24 × 128 = 3,072` fp32 MoE router logit biases (`12.0 KB` raw tensor; `15,120 B` serialized) directly on top of the untouched `61/96` (`63.54%`) reigning trunk?**

We executed a strict single-variable 48-step online Dr. GRPO experiment (**`Trajectory E3`**, `SIM-0026`) on a single Colab `G4` Blackwell GPU (`96 GB`, `87.4 min` training, `34.32 CU` total including exit gate, zero external LLM API calls in clean-room procedural synthesis, zero closed-model teachers, `$0.00` per-rollout judge API cost) and forensically audited **`100%` of all `307` rollouts** (`192` training + `96` holdout + `19` probes). We report **four verified findings**:

1. **Bit-Exact Single-Variable Isolation & `3,808×` Trainable-Param / `~2,877×` Serialized-Delta Compression:** All `192 / 192` reigning trunk attention LoRA tensors stayed bit-exact frozen (`max_abs_diff = 0.000000e+00`, `0` fold-delta tensors, `direct_answer_episode_prob = 0.0`). Training only the `12.0 KiB` (`12,288 B` raw fp32; `15,120 B` serialized `.safetensors`) router-bias vector (**`3,808×`** fewer incremental trainable parameters than `E2`'s `11,698,176`; serialized `.safetensors` **`~2,877×`** smaller than `E2`'s `~43.5 MB` incremental delta, **`4,520×`** smaller than `E2`'s `68.3 MB` composed archive [`5,562×` raw-to-archive], **`1,643×`** smaller than the `24.8 MB` trunk, and **`2.75×`** smaller total deployed footprint `24.85 MB` vs. `68.3 MB`) grew smoothly across all `24 / 24` router layers to total `L2 = 0.32732` (`max_abs = 0.01372`), inducing a **`0.6064`** live serving logit divergence at tiny policy drift (`kl_k3 = 0.001614`, max `0.002167`, `0` NaNs, `0` OOMs). Four of the five highest-L2 router layers sat inside `Inkling-2`'s recurrent looped block (`layers 14, 10, 8, 12`) plus prompt-entry `layer 1`.
2. **`12.0 KiB` Doubled Zero-System-Prompt Accuracy and Wiped Out Phantom Tool Calls (`50% → 0%`):** On `probes_v2` (`19` tasks, greedy `T = 0`), adding only `12.0 KiB` of MoE expert routing—with *zero* system-prompt dropout and *zero* no-tool episodes in training—**doubled Probe 1 (`zero_system_prompt`) from `1/6 (16.7%)` to `2/6 (33.3%)`**, **eliminated Probe 2 phantom `<tool_call>` emissions completely from `3/6 (50.0%)` down to `0/6 (0.0%)`** (`0/6` direct-answer pass), and held Probe 3 `prove_or_disprove` at `2/7 (28.6%)` while independently reproducing `E2`'s **`0.0% → 33.3%`** true-proof unlock directly from the `0.0%` frozen trunk.
3. **Matched `68.3 MB` Composed O-LoRA on Unseen Holdout at `3,808×` Fewer Trainable Params / `~2,877×` Smaller Serialized Delta (`50/96`, `p = 1.0000`):** On paired unseen `eval_holdout_r10_600` (`k = 4`, `96` rollouts, seed `20261236`), `E3` (`+15.1 KB` serialized over the `24.8 MB` trunk) scored **`50 / 96 (52.08%)`** (`records 39/40 = 97.5%`, `cyber_proto 9/32 = 28.1%`, `formal_math 2/24 = 8.3%`), tying `E2` `direct_sum_r32` (`50/96`, `p = 1.0000`) while beating `E2` by `+2` rollouts on `cyber_proto` (`9/32` vs. `7/32`), preserving higher `run_python` usage (`7/56` vs. `E2`'s `5/56`), and producing **`2` unique unseen wins** the reigning trunk missed (`cyber_rate_limiter_dos_0600` and `math_shannon_t4_extremal_0601`).
4. **Honest Gate 4 Verdict (`AB_REJECTED` for Trunk Replacement) — The Top-8 Expert Boundary Cliff:** `E3` trailed the untouched reigning trunk (`61/96 = 63.54%`) by **`-11.46 pp` (`p = 0.0074`, `e3_only = 2`, `trunk_only = 13`)**, driven exclusively by **`formal_math` (`9/24 → 2/24`, `p = 0.0391`)**, while `records` (`p = 1.0000`) and `cyber_proto` (`p = 0.3750`) remained statistically flat. Because top-8 expert selection across 128 experts is a discontinuous step function rather than a smooth dimmer, `lr = 2.0e-3` with `kl_coef = 0.0` over `8` optimizer updates knocked fragile niche `formal_math` experts across the rank `#8 → #9` cutoff. The reigning trunk (`61/96`) stays untouched in custody.

> **Mechanism Takeaway:** `12.0 KB` of native MoE router biases acts as an ultra-high-leverage **expert switchboard**—capable of unlocking latent pretrained zero-system-prompt reasoning and eliminating phantom tool calls without changing a single attention weight—precisely because small logit nudges flip discrete top-8 expert votes. Safe promotion requires either `5×–10×` lower learning rate (`2e-4`–`4e-4`) with routing-KL regularization and Deficit Round-Robin (DRR) domain stratification, or deploying a dedicated `12.0 KB` switchboard selectively under deterministic `has_tools == False` routing.

---

## 1. Strict Single-Variable Setup & Training Health

- **Frozen Anchor & Causal Isolation:** `thinkingmachines/Inkling-2-Mini-Base` anchored to untouched reigning text trunk champion `merged_r12_r18_linear` (`r = 16`, `lora_alpha = 32`, `24,839,681 B`, `0` fold-delta tensors, `61/96 = 63.54%`). Post-run tensor diff verified **`192 / 192` trunk LoRA tensors identical at `max_abs_diff = 0.000000e+00`**.
- **Trainable Parameter Budget:** Zero-initialized fp32 `router_logit_bias` wrapped onto all `24` `Inkling2LoopTopKRouter` gates (`model.language_model.layers.{0..23}.mlp.gate`, `128` routed experts, `top_k = 8`, `route_scale = 8.0`) = **`3,072` parameters (`12,288 B` raw fp32; `15,120 B` serialized `.safetensors`)**, exact `0.00e+0` Step-0 identity, `enable_per_fold_delta = false`, `olora_ortho_coef = 0.0`.
- **Clean Unconfounded Curriculum:** `48` online Dr. GRPO RLVR steps (`192` rollouts, `8` optimizer steps, `active_group_rate = 33.33%` = `16 / 48` active microbatches after skipping `9` poisoned-contrast groups) over `68` unseen `INTERNAL_RL_POOL` tasks (seeds `2600..2607`, **`direct_answer_episode_prob = 0.0`** — strictly tool-using `formal_math` `24` steps / `11` active groups, `cyber_proto` `18` steps / `4` active groups, `records` `6` steps / `1` active group under IID sampling).
- **Compute & Telemetry:** Single Colab `G4` Blackwell (`96 GB`), `87.4 min` training (`5,244.2 s`, `13.11 CU` training + `21.21 CU` exit gate = **`34.32 CU` total**, `0.00 CU` banned-GPU waste, stopped cleanly to `0.00 CU/hr`), `kl_k3 = 0.001614` (max `0.002167`, `23×` below `0.05`), probe decode **`9.67 tok/s`**, `moe_router_bias_parity = PASS`, `0` NaNs, `0` OOMs, `0` quarantined checkpoints.

---

## 2. Router Switchboard Dynamics (`12.0 KB` Evolution & Layer Concentration)

Across `8` optimizer updates (`lr = 2.0e-3`, `kl_coef = 0.0`), the `12.0 KB` bias vector grew monotonically without instability (`step 12: L2 = 0.054 → step 24: 0.171 → step 36: 0.250 → step 48: 0.32732`, `max_abs = 0.01372`), producing a **`0.6064`** live serving logit divergence relative to the frozen trunk on identical prompts.

### Top-5 Highest-L2 Router Layers at `step_0048`

| Rank | Router Layer (`128` Experts, `top_k = 8`) | Architectural Zone | Bias `L2` Norm |
|---:|---|---|---:|
| **1** | `layers.14.mlp.gate.router_logit_bias` | **Looped Recurrent Block (`6..17`)** | **`0.07657`** |
| **2** | `layers.10.mlp.gate.router_logit_bias` | **Looped Recurrent Block (`6..17`)** | `0.07156` |
| **3** | `layers.1.mlp.gate.router_logit_bias` | Prompt-Entry Routing Layer | `0.07071` |
| **4** | `layers.8.mlp.gate.router_logit_bias` | **Looped Recurrent Block (`6..17`)** | `0.07029` |
| **5** | `layers.12.mlp.gate.router_logit_bias` | **Looped Recurrent Block (`6..17`)** | `0.06914` |

Four of the five largest routing shifts peaked modestly above the 24-layer uniform RMS (`0.0668`) inside `Inkling-2`'s shared looped middle block (`layers 6..17`, executed across `3` recurrent passes per token)—where every `±0.01` router nudge compounds across loop iterations—alongside early prompt-entry `layer 1`, explaining how `12.0 KiB` moved downstream serving logits by `0.6064`.

---

## 3. Gate 4 Exit Evaluation — `probes_v2` & Paired Unseen Holdout (`96` Rollouts)

### 3.1 `probes_v2` (`19` Tasks, Greedy `T = 0`)

| Checkpoint | Adapter / Delta Footprint | Total (`19`) | Probe 1: Zero-Sys (`6`) | Probe 2: Direct Answer (`6`) | Probe 2: Phantom `<tool_call>` (`6`) | Probe 3: Prove/Disprove (`7`) |
|---|---:|---:|---:|---:|---:|---:|
| `trunk_merged_r12_r18_linear` | `24.8 MB` trunk | `3 / 19` | `1 / 6` (`16.7%`) | `0 / 6` (`0.0%`) | `3 / 6` (`50.0%`) | `2 / 7` (`28.6%`; F `50.0%`, T `0.0%`) |
| `e2_direct_sum_r32` ([EFM-TR-14](./14-olora-weight-orthogonality-activation-interference.md)) | `68.3 MB` composed (`11.70M` train.) | **`5 / 19`** | `1 / 6` (`16.7%`) | `0 / 6` (`0.0%`) | `3 / 6` (`50.0%`) | **`4 / 7` (`57.1%`; F `75.0%`, T `33.3%`)** |
| **`e3_moe_router_bias_step48`** | **`+12.0 KB` (`3,072` train.)** | `4 / 19` | **`2 / 6` (`33.3%`)** | `0 / 6` (`0.0%`) | **`0 / 6` (`0.0%`)** | `2 / 7` (`28.6%`; F `25.0%`, **`T 33.3%`**) |

Without a single no-tool or zero-system-prompt training episode, **`12.0 KB`** of MoE routing doubled Probe 1 (`1/6 → 2/6`) and dropped phantom `<tool_call>` emissions from **`50.0%` to `0.0%`**—confirming that clean zero-system-prompt reasoning and non-spam compliance already reside inside `Inkling-2`'s frozen pretrained experts and were previously losing close top-8 router votes.

### 3.2 Paired Unseen `eval_holdout_r10_600` (`24` Tasks × `k = 4` = `96` Rollouts, Seed `20261236`)

| Arm (`96` Paired Rollouts) | Adapter / Delta Footprint | Overall (`96`) | 95% Wilson CI | `records` (`40`) | `cyber_proto` (`32`) | `formal_math` (`24`) | Exact McNemar `p` vs. Trunk |
|---|---:|---:|---|---:|---:|---:|---|
| **`trunk_merged_r12_r18_linear`** | `24.8 MB` trunk | **`61 / 96` (`63.54%`)** | `[53.6%, 72.5%]` | **`40 / 40` (`100.0%`)** | **`12 / 32` (`37.5%`)** | **`9 / 24` (`37.5%`)** | Baseline Champion (untouched) |
| **`e3_moe_router_bias_step48`** | **`+12.0 KB` over trunk** | **`50 / 96` (`52.08%`)** | `[42.2%, 61.8%]` | **`39 / 40` (`97.5%`)** | **`9 / 32` (`28.1%`)** | `2 / 24` (`8.3%`) | `-11.46 pp` (`p = 0.0074`, `+2 / -13`) |
| `e2_direct_sum_r32` (Ref.) | `68.3 MB` composed (`~43.5 MB` train.) | `50 / 96` (`52.08%`) | `[42.2%, 61.8%]` | `39 / 40` (`97.5%`) | `7 / 32` (`21.9%`) | `4 / 24` (`16.7%`) | `-11.46 pp` (`p = 0.000977`); vs. `E3` `p = 1.0000` |

- **Per-domain exact McNemar (`E3` vs. Trunk):** `records` `p = 1.0000` (`+0 / -1`), `cyber_proto` `p = 0.3750` (`+1 / -4`), **`formal_math` `p = 0.0391` (`+1 / -8`)**.
- **Per-domain exact McNemar (`E3` vs. `E2`):** Overall tied `50/96` (`p = 1.0000`, `+4 / -4`), `cyber_proto` `+2 / -0` (`p = 0.5000`), `formal_math` `+1 / -3` (`p = 0.6250`), `records` `+1 / -1` (`p = 1.0000`).
- **Tool Usage & Unique Wins:** `E3` preserved `run_python` invocations at `7 / 56` on `cyber_proto + formal_math` (`3/32` cyber, `4/24` math, vs. `E2`'s `5/56` and trunk's `11/56`) and `39 / 40` on `records`, while recording **`2` unique unseen rollout wins** over the reigning trunk (`cyber_rate_limiter_dos_0600` rollout `0`, `math_shannon_t4_extremal_0601` rollout `2`).

---

## 4. Root-Cause Dissection: The Top-8 Expert Boundary Cliff

Why did `12.0 KB` hold `records` at `97.5%`, boost Probe 1 and eliminate phantom tool calls, yet knock `formal_math` from `9/24` down to `2/24`?

1. **Discrete Step-Function Sensitivity Across 128 Experts:** Unlike continuous LoRA weight updates, `top_k = 8` MoE gating is a hard threshold: an expert sitting at rank `#8` receives full routing weight, while a `0.01` logit nudge down to rank `#9` drops its contribution discontinuously to **`0.0`**. Inside a 3-pass looped block (`layers 6..17`), even tiny unregularized router biases (`lr = 2.0e-3`, `kl_coef = 0.0`, `L2 = 0.327`) compound across recurrences into a `0.6064` serving logit shift.
2. **Redundant vs. Niche Expert Circuits:** `records` tasks activate redundant general-purpose coding/extraction experts (swapping one boundary expert leaves `39/40 = 97.5%` intact). Hard Lean 4 `formal_math` relies on a narrow set of specialist symbolic-algebra experts—nudging even one or two of them below rank `#8` causes sharp pass-rate cliffs (`9/24 → 2/24`, `p = 0.0391`).
3. **IID Sampling Variance & Immediate Engineering Fixes:** Under IID sampling over `48` steps, `records` received only `6 / 48` (`12.5%`) steps (`1` active group), motivating immediate hardening in the training harness: pre-step router-bias parity enforcement, diagnostic separation for verifier codes, and replacing IID domain sampling with **incremental Deficit Round-Robin (DRR) stratification** so positive-weight domains cannot be starved in future short runs.

### Engineering Prescription

- **Never treat `lr = 2.0e-3, kl_coef = 0.0` as safe for global MoE router-bias tuning:** Future global router-bias sweeps should cut learning rate `5×–10×` (`2e-4`–`4e-4`), apply explicit **routing-KL regularization** on the pre-top-k gate distribution, and pair with DRR domain stratification.
- **Exploit `12.0 KB` Switchboards Under Deterministic Routing:** Because a `12.0 KB` router-bias file loads in microseconds and leaves all `192` trunk LoRA weights untouched, a dedicated `12.0 KB` switchboard can be hot-swapped specifically for **`has_tools == False` (zero-system-prompt / direct-chat)** requests—capturing the Probe 1 (`1/6 → 2/6`) and phantom-tool (`50% → 0%`) gains with **zero risk** to tool-using `formal_math` routing.

---

## 5. Forensic Audit, Provenance & Custody

- **100% Trace Audit (`307 / 307` Rollouts):**
  - Training (`192 / 192`): `59` passes, `0` `sorryAx`, `0` custom axioms, `0` infra errors.
  - Unseen Holdout (`96 / 96`): `50` passes, `0` `sorryAx`, `0` custom axioms, `0` infra errors, `0` form suspects.
  - `probes_v2` (`19 / 19`): `4` passes, `0` `sorryAx`, `0` infra errors.
  - Compiler false negatives across all `307` rollouts: **`0`**.
- **Cryptographic Custody & Economics:** **`5 / 5`** SHA-256 attestation hashes verified, hash-chained in `SIM_LEDGER.jsonl` (`SIM-0026`), `100%` clean-room procedural synthesis (**zero external LLM API calls, zero closed-model teacher distillation**), compiled deterministic Rust & Lean 4 verification (**`$0.00` per-rollout judge API cost**). The reigning `61/96` text trunk champion remains untouched in custody.

*Be the tide. Raise all intelligence.*
