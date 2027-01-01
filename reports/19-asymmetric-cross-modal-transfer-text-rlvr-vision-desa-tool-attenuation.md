# Asymmetric Cross-Modal Transfer in Single-GPU Sovereign RLVR: +39.58 pp Text-RLVR-to-Vision Execution Transfer vs. DESA Tool Attenuation on Unrouted Text, Locking Dynamic Top-1 Cartridge Routing

**Technical Report EFM-TR-19** · **English for Machines (Julie Sovereign RLVR Lineage)**  
**Date:** December 30, 2026  
**Author:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`), English for Machines  
**Zenodo DOI:** [`10.5281/zenodo.25823947`](https://doi.org/10.5281/zenodo.25823947) *(v1.0; Concept DOI: `10.5281/zenodo.25823946`)*  
**Companion Reports:** [EFM-TR-04](./04-project-laura-vision-tower-lora-disentanglement.md) · [EFM-TR-09](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md) · [EFM-TR-13](./13-multi-expert-lora-cosine-wall-top1-routing.md) · [EFM-TR-14](./14-olora-weight-orthogonality-activation-interference.md) · [EFM-TR-15](./15-12kb-moe-router-bias-switchboard-top8-cliff.md) · [EFM-TR-16](./16-intrinsic-looped-attention-interference-blind-top1-routing-egraph.md) · [EFM-TR-17](./17-clean-room-python-rft-4-realm-discovery-quartet-rlvr.md) · [EFM-TR-18](./18-phase-c-vlm-dr-grpo-desa-spectral-multimodal-merge.md)  
**Artifacts & Reproducibility:** [Storefront & Open Benchmarks](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.pdf)

---

## Abstract

In [EFM-TR-18](./18-phase-c-vlm-dr-grpo-desa-spectral-multimodal-merge.md), our Phase C multimodal RLVR run lifted unseen high-resolution engineering-drawing accuracy (`mme_4k`, `100%` real `0 B`-EXIF pixels) from `34 / 48` (`70.83%`) zero-shot to `43 / 48` (`89.58%`) in `24` strict-binary `Dr. GRPO` steps, and **DESA** (*Delivered-Energy Spectral Allocation*, Zhao et al., `arXiv:2612.39741v2`, ICLR 2027) preserved `0.00 pp` vision loss (`43 / 48`) while setting an all-time Julie `probes_v2` record of `9 / 19` (`47.37%`). Two causal attribution questions were deliberately left open before claiming unrouted trunk unification: (1) does unrouted DESA preserve Julie's full `96`-rollout `eval_holdout_r10_600` text and formal-proof trunk (`61 / 96 = 63.54%`), and (2) how much of the text-only trunk's surprising `34 / 48` (`70.83%`) zero-shot vision baseline came from frozen pretrained vision priors versus genuine cross-modal transfer from pure text RLVR?

In a clean read-only follow-up evaluation burst (**`SIM-0032`**, single Colab `G4` Blackwell `96 GB`, `27.14 CU`, `100%` clean-room `INTERNAL_RL_POOL` procedural tasks with **zero external LLM API calls, zero closed-model teacher distillation, and `$0.00` per-rollout judge API cost** via compiled zero-dependency Rust verifiers; **`144 / 144` raw traces 100% forensically audited** with `0` `sorryAx` passes, `0` custom axioms, `0` spec-holes, `0` form faults, and `0` infra errors), we find a sharp **cross-modal asymmetry**:

1. **Text-to-Vision Transfer Is Massive and Causal (`+39.58 pp`, `p = 0.000546`):** Raw untouched `thinkingmachines/Inkling-2-Mini-Base` (`zero_lora_verified = true`, `max_lora_B_abs = 0.0`) scored **`15 / 48` (`31.25%`)** on `mme_4k`, despite achieving **`15 / 15` (`100.0%`) precision** whenever it wrote `answer.txt` and reading the exact ground-truth numeric value from pixels in `24 / 48` (`50.0%`) of rollouts (`9 / 33 = 27.27%` of failures OCR'd the exact value inside `<think>`/text without calling `write_file`). Pure text-only RLVR (`merged_r12_r18_linear`, zero vision training) unlocked executive termination (`write_file` `15 / 48 → 35 / 48`), driving a **`+19 / 48` (`+39.58 pp`, exact two-sided McNemar `p = 0.000546`)** zero-shot jump to `34 / 48` (`70.83%`), before `r24` VLM `Dr. GRPO` and DESA added another **`+9 / 48` (`+18.75 pp`, `p = 0.0225` / `0.0490`)** to **`43 / 48` (`89.58%`, `+58.33 pp` total vs. raw base, `p = 5.774e-8`)**.
2. **Vision-to-Text Static Merging Regresses Unrouted Text (`-25.00 pp`, `p = 3.032e-6`) via an Unexpected Mechanism — `run_python` Tool Attenuation, Not Formal-Math Collapse:** Under live `EFM-TR-04` serving parity (`PASS`, `167 / 167` modules), unrouted DESA scored **`37 / 96` (`38.54%`)** versus untouched trunk `61 / 96` (`63.54%`). Contrary to our prior hypothesis from [EFM-TR-14](./14-olora-weight-orthogonality-activation-interference.md)–[EFM-TR-16](./16-intrinsic-looped-attention-interference-blind-top1-routing-egraph.md), DESA achieved the highest **`formal_math`** retention among `EFM-TR-14`–`EFM-TR-19` perturbations (**`6 / 24 = 25.00%`**, `p = 0.4531` n.s., `2` DESA-only wins; vs. `4 / 24`, `2 / 24`, `1 / 24`, and matching `EFM-TR-13`'s `50/50` merge) and tied `E3` for best **`cyber_proto`** retention (**`9 / 32 = 28.12%`**, `p = 0.2500` n.s., `8 / 8` IAM). Instead, `18` of `26` trunk-only misses concentrated in **`records` (`40 / 40 → 22 / 40 = 55.00%`, `p = 7.629e-6`)**, where **`22 / 22` (`100.0%`) of passes called `run_python`, `0 / 14` passed without `run_python`, and `14 / 18` (`77.78%`) of misses skipped `run_python` completely**—the exact same tool-attenuation shift that propelled zero-tool `probes_v2` to `9 / 19` (`47.37%`).
3. **Architectural Lock — `dynamic_top_1` Cartridge Routing:** Text-only RLVR transfers cleanly forward into vision, whereas merging a VLM specialist backward into a tool-heavy text trunk attenuates `run_python`. We therefore keep `enable_desa_merge = false` strictly opt-in, vault untouched `merged_r12_r18_linear` (`61 / 96`) as reigning text/proof trunk, and compose our three verified sovereign specialists—`merged_r12_r18_linear` (text/proofs `61 / 96`), `step3b_grpo_adapter` (4-Realm Discovery Quartet `97 / 176`), and `merged_multimodal_desa` (high-res `mme_4k` VLM `43 / 48` + `probes_v2` `9 / 19`)—behind **`dynamic_top_1` routing** for exact `0.00 pp` trunk forgetting.

---

## 1. Stage 1 — Unrouted DESA Text and Formal-Proof Retention (`eval_holdout_r10_600`)

We evaluated the promoted Phase C DESA multimodal checkpoint (`merged_multimodal_desa.tar.gz`, `beta = 0.5`, `retention_floors = [0.5, 0.25]`, `mean_retained_energy = 0.892127`, `142 / 142` vision-connector tensors preserved bit-identical) directly on the exact same `24` unseen `INTERNAL_RL_POOL` tasks × `k = 4` (`96` paired rollouts, `seed = 20261236`) used across [EFM-TR-07](./07-per-fold-delta-lora-looped-transformers.md)–[EFM-TR-16](./16-intrinsic-looped-attention-interference-blind-top1-routing-egraph.md). Live `EFM-TR-04` serving parity verified **`PASS`** across all `167 / 167` active modules (`base_diff = 0.00e+00`, `on_diff = 0.00e+00`, `divergence = 2.98e+00`).

| Domain (`eval_holdout_r10_600`, `seed = 20261236`) | Untouched Trunk (`merged_r12_r18_linear`) | Unrouted DESA (`merged_multimodal_desa`) | DESA 95% Wilson CI | Paired (`b/d/t/f`) | Delta (`pp`) | Exact McNemar `p` |
|---|---:|---:|---|---:|---:|---:|
| **`formal_math`** (`24` rollouts) | `9 / 24` (`37.50%`) | **`6 / 24` (`25.00%`)** | `[12.00%, 44.90%]` | `4/2/5/13` | `-12.50 pp` | `0.4531` (n.s.) |
| **`cyber_proto`** (`32` rollouts) | `12 / 32` (`37.50%`) | **`9 / 32` (`28.12%`)** | `[15.56%, 45.37%]` | `9/0/3/20` | `-9.38 pp` | `0.2500` (n.s.) |
| **`records`** (`40` rollouts) | `40 / 40` (`100.0%`) | **`22 / 40` (`55.00%`)** | `[39.83%, 69.29%]` | `22/0/18/0` | **`-45.00 pp`** | **`7.629e-6`** |
| **Overall (`96` rollouts)** | **`61 / 96` (`63.54%`)** | **`37 / 96` (`38.54%`)** | `[29.43%, 48.54%]` | `35/2/26/33` | **`-25.00 pp`** | **`3.032e-6`** |

*(Paired counts `b/d/t/f` denote `both_pass / desa_only / trunk_only / both_fail`; `p` is exact two-sided McNemar.)*

### The Unexpected Mechanistic Twist: Tool Attenuation, Not Formal-Proof Collapse

Before running `SIM-0032`, our pre-registered hypothesis in [EFM-TR-18](./18-phase-c-vlm-dr-grpo-desa-spectral-multimodal-merge.md) was that DESA's `10.8%` spectral tail truncation would clip fragile `formal_math` circuits while sparing robust `records`, just as every earlier static merge had done (`EFM-TR-14` `O-LoRA` `direct_sum_r32`: `records 39/40`, `formal_math 4/24`; `EFM-TR-15` `12 KB` MoE router bias: `records 39/40`, `formal_math 2/24`; `EFM-TR-16` unconfounded `O-LoRA` `direct_sum_r32`: `records 38/40`, `formal_math 1/24`).

The empirical traces flipped that prediction on its head:

1. **Strong Formal-Math and Cyber-Protocol Retention (Best Among `TR-14`–`TR-19` Perturbations):** DESA held `formal_math` at **`6 / 24` (`25.00%`, `p = 0.4531` n.s., matching `EFM-TR-13`'s `50/50` merge)**—including **`2` DESA-only wins** on `math_shannon_t4_extremal_0601` (`k = 2, 3`) that the untouched trunk missed—and tied `E3` on `cyber_proto` at **`9 / 32` (`28.12%`, `p = 0.2500` n.s.)** with `8 / 8` (`100.0%`) on `cyber_iam_delegation_safety` and `1 / 8` on `antijam`.
2. **Root Cause Verified Directly in `records` Traces (`14 / 18` Misses Skipped `run_python`):** Across all `40` `records` rollouts, **`22 / 22` (`100.0%`) of DESA's passes invoked `run_python`**, **`0 / 14` rollouts that skipped `run_python` passed**, and **`14 / 18` (`77.78%`) of DESA's `records` misses skipped `run_python` completely** (overall `eval_holdout_r10_600` `run_python` rate dropped to `33 / 96 = 34.38%`).
3. **One Unified Mechanism Explains Both `TR-18` and `TR-19`:** In [EFM-TR-18](./18-phase-c-vlm-dr-grpo-desa-spectral-multimodal-merge.md), DESA also attenuated tool calls on `mme_4k` (`view_image = 4.17%`, `run_python = 0.0%` vs. `r24`'s `58.33%` / `14.58%`) while hitting `48 / 48` clean `finish` and setting Julie's all-time `probes_v2` high (`9 / 19 = 47.37%`, where Probe 2 explicitly penalizes phantom `<tool_call>` emissions). Spectral tail pruning plus merging with a visual direct-reading specialist suppressed the default `run_python` reflex—which helps zero-tool direct-answer probes (`probes_v2`) and direct pixel-to-answer inspection (`mme_4k`), but breaks multi-file accounting/science aggregation (`records`) that requires Python execution.

| Static Merge Lineage (`eval_holdout_r10_600`, `96` Rollouts) | `formal_math` (`24`) | `cyber_proto` (`32`) | `records` (`40`) | Overall (`96`) | `probes_v2` (`19`) |
|---|---:|---:|---:|---:|---:|
| Untouched Trunk (`merged_r12_r18_linear`, [EFM-TR-09](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md)) | **`9 / 24` (`37.50%`)** | **`12 / 32` (`37.50%`)** | **`40 / 40` (`100.0%`)** | **`61 / 96` (`63.54%`)** | `3 / 19` (`15.79%`) |
| `E2` `O-LoRA` `direct_sum_r32` ([EFM-TR-14](./14-olora-weight-orthogonality-activation-interference.md)) | `4 / 24` (`16.67%`) | `7 / 32` (`21.88%`) | `39 / 40` (`97.50%`) | `50 / 96` (`52.08%`) | `5 / 19` (`26.32%`) |
| `E3` `12 KB` MoE Router-Bias ([EFM-TR-15](./15-12kb-moe-router-bias-switchboard-top8-cliff.md)) | `2 / 24` (`8.33%`) | `9 / 32` (`28.12%`) | `39 / 40` (`97.50%`) | `50 / 96` (`52.08%`) | `4 / 19` (`21.05%`) |
| `slot 55` Unconfounded `O-LoRA` `direct_sum_r32` ([EFM-TR-16](./16-intrinsic-looped-attention-interference-blind-top1-routing-egraph.md)) | `1 / 24` (`4.17%`) | `8 / 32` (`25.00%`) | `38 / 40` (`95.00%`) | `47 / 96` (`48.96%`) | `8 / 19` (`42.11%`) |
| **Phase C DESA Multimodal Merge (`EFM-TR-19`, unrouted)** | **`6 / 24` (`25.00%`)** | **`9 / 32` (`28.12%`)** | `22 / 40` (`55.00%`) | `37 / 96` (`38.54%`) | **`9 / 19` (`47.37%`)** |

---

## 2. Stage 2 — Raw Zero-LoRA Base Attribution on `mme_4k`: `+39.58 pp` Text-RLVR-to-Vision Execution Transfer

To decompose how much of Julie's `34 / 48` (`70.83%`) zero-shot `mme_4k` performance in [EFM-TR-18](./18-phase-c-vlm-dr-grpo-desa-spectral-multimodal-merge.md) came from frozen pretrained vision weights versus pure text-only RLVR, we evaluated raw untouched `thinkingmachines/Inkling-2-Mini-Base` on the identical `12` unseen `mme_4k` engineering drawings × `k = 4` (`48` paired rollouts, `seed = 20263024`, `100%` real `0 B`-EXIF pixels) with verified zero-LoRA weights (`zero_lora_verified = true`, `max_lora_B_abs = 0.0`).

### Raw Base Forensic Breakdown: Sharp Eyes, Broken Executive Termination

Raw untouched `Inkling-2-Mini-Base` scored **`15 / 48` (`31.25%`, 95% Wilson CI `[19.95%, 45.33%]`)** across `8 / 12` (`66.67%`) active groups (`aec_bim 3/12`, `cad_steel_pcb 4/12`, `geospatial_civil 5/12`, `industrial_marine 3/12`), averaging `6.69` turns and `990.3` output tokens (`view_image = 89.58%`, `run_python = 6.25%`).

Inspecting all `48` raw-base traces exposed a striking behavioral bottleneck:

- **`15 / 15` (`100.0%`) precision when writing `answer.txt`:** Every single raw-base rollout that successfully called `write_file("answer.txt")` passed the deterministic Rust verifier.
- **`33 / 33` (`100.0%`) of failures never wrote `answer.txt`:** `20` looped `view_image` until hitting `max_turns`, `7` exhausted `output_token_limit`, `3` hit `truncated_tool_call`, and `3` called `finish` without writing `answer.txt`.
- **`9 / 33` (`27.27%`) of failed rollouts literally OCR'd the exact ground-truth numeric value inside `<think>` or assistant text** without emitting `write_file("answer.txt")`. In other words, raw base perceived the exact answer from pixels on **`24 / 48` (`50.0%`)** of rollouts, yet threw away `9` of those `24` solves (`37.5%`) to looping and non-termination.

### Complete 4-Stage Clean-Room `mme_4k` Attribution Ladder (`seed = 20263024`)

| Stage (`48` Paired `mme_4k` Rollouts, `100%` Real Pixels) | Strict Pass (`48`) | 95% Wilson CI | Execution / Termination | Incremental Delta (`pp`) | Cumulative vs. Raw Base | Exact Two-Sided McNemar `p` |
|---|---:|---|---:|---:|---:|---|
| **1. Raw Untouched Base** (`Inkling-2-Mini-Base`, zero LoRA) | `15 / 48` (`31.25%`) | `[19.95%, 45.33%]` | `15 / 48` `answer.txt` (`15/15` prec.) | Baseline | Baseline | — |
| **2. Pure Text-Only RLVR Trunk** (`merged_r12_r18_linear`, `0` vision steps) | **`34 / 48` (`70.83%`)** | `[56.82%, 81.76%]` | **`35 / 48` `answer.txt`** | **`+19 / 48` (`+39.58 pp`)** | `+39.58 pp` | **`p = 0.000546`** (`+24 / -5` vs. Base) |
| **3. `r24` VLM Specialist** (`Dr. GRPO`, `+71` vision-connector LoRA) | **`43 / 48` (`89.58%`)** | `[77.83%, 95.47%]` | **`43 / 48` `answer.txt`** | **`+9 / 48` (`+18.75 pp`)** | **`+58.33 pp`** | **`p = 0.022461`** vs. Trunk · **`p = 5.774e-8`** vs. Base (`+29 / -1`) |
| **4. DESA Multimodal Merge** (`merged_multimodal_desa`) | **`43 / 48` (`89.58%`)** | `[77.83%, 95.47%]` | **`48 / 48` `answer.txt` & clean `finish`** (`4.69` turns) | `0.00 pp` vs. `r24` | **`+58.33 pp`** | **`p = 0.049042`** vs. Trunk · **`p = 5.774e-8`** vs. Base (`+29 / -1`) |

Pure text-only RLVR (`records`, `cyber_proto`, `formal_math`—zero images ever seen during post-training) contributed **`67.9%` (`+39.58` of `+58.33 pp`)** of the entire raw-base-to-VLM accuracy climb simply by instilling disciplined multi-turn executive control (`write_file` completion jumping `15 / 48 → 35 / 48`) on top of frozen pretrained vision features. Dedicated multimodal `Dr. GRPO` across `71` vision-connector LoRA layers then closed the remaining perceptual and verification gap (`+18.75 pp` to `89.58%`, `p = 0.0225`), and DESA preserved `100%` of that vision lift (`0.00 pp` loss, `4.69` mean turns, `427.2` mean output tokens vs. raw base's `6.69` turns / `990.3` tokens).

---

## 3. Forensic Audit, Compute Custody, and Production Cartridge Architecture

- **100% Forensic Trace Audit (`144 / 144` Rollouts):** All `96` unrouted DESA `eval_holdout_r10_600` traces and all `48` raw-base `mme_4k` traces were audited locally with **`0`** `sorryAx` passes, **`0`** custom axioms, **`0`** spec-holes, **`0`** form faults, and **`0`** infra errors. A single `STATEMENT_TAMPERED` event (`math_shannon_t2_t3_cones_0601 k = 1`) was confirmed to be a legitimate syntax rejection (`c**2` instead of `c^2` → `strict_pass = False, reward = 0.0`).
- **Compute Discipline & Clean-Room Economics:** The full `SIM-0032` burst ran on a single Colab `G4` Blackwell (`RTX PRO 6000 Blackwell 96 GB`) for **`27.14 CU`**, after which the GPU was hard-stopped cleanly to `0.00 CU/hr`. Optional Stage 3 (`linear_r10_600`) was intentionally skipped for compute discipline once Stage 1 and Stage 2 settled both causal hypotheses decisively. Every task used `100%` clean-room `INTERNAL_RL_POOL` procedural synthesis (**zero external LLM API calls, zero closed-model teacher distillation**) and compiled zero-dependency Rust verification (**`$0.00` per-rollout judge API cost**).
- **Locked Sovereign Production Architecture (`dynamic_top_1` Cartridge Routing):** Together, [EFM-TR-13](./13-multi-expert-lora-cosine-wall-top1-routing.md)–[EFM-TR-19](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md) converge on one clean architectural law for single-GPU looped MoE RLVR: **train forward from the reigning text trunk to inherit `+39.58 pp` executive transfer, but never overwrite the trunk backward via static superposition.** Julie therefore runs with `enable_desa_merge = false` (opt-in only for VLM composition) across three isolated, hot-swappable cartridges behind `dynamic_top_1` routing (`0.00 pp` trunk forgetting):
  1. **Core Text & Formal-Proof Trunk (`merged_r12_r18_linear`):** `61 / 96` (`63.54%`) unseen holdout (`records 40/40 = 100.0%`, `cyber_proto 12/32`, `formal_math 9/24`).
  2. **Scientific-Discovery Quartet Specialist (`step3b_grpo_adapter`, [EFM-TR-17](./17-clean-room-python-rft-4-realm-discovery-quartet-rlvr.md)):** `97 / 176` (`55.11%`, `p = 0.00187`, `89.20%` `run_python`, `68 / 68 = 100.0%` blind prompt-only routing).
  3. **Phase C Multimodal VLM Champion (`merged_multimodal_desa`, [EFM-TR-18](./18-phase-c-vlm-dr-grpo-desa-spectral-multimodal-merge.md)):** `43 / 48` (`89.58%`, `p = 5.774e-8` vs. raw base, `12 / 12` `mme_cad_steel_pcb`, `48 / 48` clean `finish`) plus `9 / 19` (`47.37%`) all-time `probes_v2` high.

*Be the tide. Raise all intelligence.*
