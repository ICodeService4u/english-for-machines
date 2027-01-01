# Project Laura: Multi-Turn Blueprint Grounding, Deterministic Process Verification, and Cross-Engine Vision-Tower LoRA Disentanglement on Qwen2.5-VL-7B

**Technical Report EFM-TR-04** · **English for Machines (External Commercial Research Edition)**  
**Date:** December 14, 2026  
**Authors:** Brian Kam · Michael Spletstoser, English for Machines (EFM)  
**Companion Reports:** [EFM-TR-01: Zero Gradient](./01-zero-gradient-at-the-frontier.md) · [EFM-TR-02: 4K Schematics](./02-no-planted-traps-4k-schematics.md) · [EFM-TR-03: Domains Are Dead](./03-domains-are-dead-generalist-reasoning-stack.md) · [EFM-TR-05: Single-GPU Formal Proof RLVR](./05-single-gpu-formal-proof-rlvr.md)  
**Artifacts:** [PDF Version](./04-project-laura-vision-tower-lora-disentanglement.pdf) · [Catalog & Open-Source Benchmarks](https://github.com/ICodeService4u/english-for-machines)

---

## Abstract

Under a four-tool Hermes JSON engineering audit interface across `260` multi-sheet synthetic schematic tasks, unadapted `Qwen/Qwen2.5-VL-7B-Instruct` scores **`0.0%` strict pass** (`0/260`; mean partial reward `R = 0.0078` at `rp=1.05`, `0.0016` at `rp=1.00`), emitting `280` (`rp=1.05`) or `248` (`rp=1.00`) invalid tool calls and missing `93.8%` (`61/65`) to `98.5%` (`64/65`) of `90°`-rotated field-change stamps. We study **Project Laura**, a procedural four-domain engineering schematic and technical-archive benchmark (`3,492` reference-verified tasks across training, development, and evaluation splits) paired with a deterministic, rule-based Rust verifier evaluating both submitted calculations and recorded investigative evidence.

Across **Training Phase 1** supervised fine-tuning (SFT), **Training Phase 2** online Group Relative Policy Optimization (GRPO), **Verification Audit Stage 1** (preregistered cross-engine log-probability parity), and **Verification Audit Stage 2** (`65` controlled suite evaluations at `rp=1.00`), we separate *serving effects* (toggling vision-tower LoRA adapters at a fixed checkpoint) from *training effects* (comparing SFT vs. GRPO under fixed serving):

1. **Serving Effect (Primary Finding):** Launching `vLLM 0.35.0` with `--enable-lora` alone (Arm 3) emits `130` `PunicaWrapper` visual-weight ignore warnings per boot and matches language-only serving (`4/4` locked `PASS` vs. PyTorch LM-Only Arm 2; `3 INCONCLUSIVE` and `1 FAIL` vs. Full PyTorch Arm 1), omitting all `192` trained ViT MLP LoRA tensors (`vis_rel_l2 = 0.95–1.06`). Restoring unmerged tower-connector LoRA via `--enable-tower-connector-lora --generation-config vllm` (Arm 4b) passes `4/4` static and `4/4` dynamic locked parity gates without the `6.9%–9.0%` `bfloat16` ViT rounding drift of offline adapter merging, lifting strict pass by **`+24.2 pp` at `2W-Step90`** (`51/260 → 114/260`, `+63/−0`, McNemar `p = 2.2 × 10⁻¹⁹`; seed-family cluster 95% CI `[+19.6, +28.9 pp]`) and **`+17.6 pp` pooled across all six checkpoints** (`+288/−14`; seed-family 95% CI `[+14.5, +20.8 pp]`), including `40.0% → 77.5%` on Suite A panels and `10.0% → 76.7%` (`+66.7 pp`) on in-domain Suite B piping in `SFT-2W`.
2. **Training Effect Under Fixed Serving:** Evaluated under fixed serving, historical single-seed GRPO (trained when Phase 2 `vLLM` rollouts omitted ViT LoRAs) outperformed `SFT-2W` under controlled LM-Only serving (`38/260 → 51/260`, `+14/−1`, task `p = 9.8 × 10⁻⁴`, family `p = 0.0137`), whereas under Full Arm 4b serving overall lift was modest and non-significant (`111/260 [42.7%] → 114/260 [43.8%]`, `+5/−2`, `p = 0.453`), alongside exploratory directional gains on held-out Suites B2+B3 (`3/120 → 8/120`, `p = 0.0625` in 2W; `7/120 → 14/120`, task `p = 0.0391`, family `p = 0.0938` in 1W-Strict).
3. **Training Telemetry & External Control:** Guarded partial shaping produced intra-group reward variation (`σ > 0`) in `82.8%` (1W) and `93.6%` (2W) of rollout groups vs. `54.3%` under binary `0/1` strict scoring, while `DocVQA-150` containment remained `88.0%–90.0%` under Full Arm 4b vs. `89.3%` on controlled Base (paired question-level sign-flip `p = 0.165` vs. LM-Only, 95% CI `[−3.9, +0.3 pp]`).

---

## 1. Benchmark Scope, Positioning, and Four-Domain Matrix

### 1.1 Positioning Relative to Multimodal RL and Engineering Drawing Benchmarks

Group Relative Policy Optimization (GRPO) [1, 2] replaces a learned value critic with intra-group Monte-Carlo baselines, motivating recent token-level normalization refinements including DAPO's group-active-token denominator [3] and Dr. GRPO's fixed-budget denominator [4]. In multimodal tool-use RL, DeepEyes [8] demonstrated end-to-end reinforcement learning for iterative image-cropping trajectories on natural and document imagery, DrawingVQA [9] benchmarked static question answering across real construction drawings, and DocVQA [10] established single-page document VQA evaluation. Concurrently, parameter-efficient Low-Rank Adaptation (LoRA) [5] and multi-tenant Punica kernels [6] power colocated `vLLM + PyTorch` RL pipelines where rollout workers serve dynamic adapters updated every step by the learner.

Project Laura investigates three coupled questions within this colocated RLVR regime:
1. **Cross-engine multimodal adapter fidelity:** holding model weights and greedy decoding fixed on `Qwen2.5-VL-7B-Instruct` [7] to isolate vision-tower LoRA serving effects from SFT and GRPO training updates;
2. **Five-axis deterministic process-and-outcome verification:** grading multi-sheet visual localization, orientation handling, specification retrieval, causal action ordering, and exact engineering calculations with zero LLM judges; and
3. **Cross-discipline evaluation:** across seen and held-out schematic families.

Because all runs evaluate one 7B backbone under a shared four-tool grammar, empirical claims are scoped strictly to this model, tool interface, and synthetic benchmark.

### 1.2 Investigation Interface and Four-Domain Evaluation Suite

Each task situates an engineering audit across one to three schematic sheets (complexity tiers `T0` through `T3`) and a multi-document technical reference archive. Through four structured tools—`view_image` (normalized sub-region crop and `90°` rotation), `search_docs`, `read_doc`, and `submit_answer`—operating under a four-image sliding visual context cap, the agent must inspect margin and field annotations to identify the governing specification and active field revision, retrieve the applicable rules from competing archive documents, inspect target equipment zones across sheets, and compute exact intermediate and final quantities.

The benchmark comprises `3,492` deterministically verified synthetic tasks with zero seed overlap across development (`32`), one-domain SFT (`400`) and GRPO (`1,200`), two-domain SFT (`400`) and GRPO (`1,200`), and four frozen evaluation suites totaling `260` tasks across `65` seed families (instantiated across `T0`, `T1`, `T2`, and `T3`; Table 1), supplemented by Suite C (`HuggingFaceM4/DocumentVQA` [10] `validation[:150]`). Automated reference replay verified deterministic solvability and structural archive symmetry across all `3,492` tasks.

**Table 1:** Four-Domain Synthetic Engineering Evaluation Matrix (`260` Engineering Tasks across `65` Seed Families × `4` Tiers `T0–T3`). Suite B is out-of-distribution (OOD) for 1-world models and in-domain (ID) for 2-world models; Suites B2 and B3 remain held-out unseen disciplines throughout.

| Attribute | Suite A: Electrical Panels (`20 × 4 = 80`) | Suite B: Piping & Valves (`15 × 4 = 60`) | Suite B2: Commercial HVAC (`15 × 4 = 60`) | Suite B3: Structural Trusses (`15 × 4 = 60`) |
|---|---|---|---|---|
| **Regime Role** | In-Domain in 1W & 2W | OOD in 1W; In-Domain in 2W | Held-Out Unseen Discipline | Held-Out Unseen Discipline |
| **Drawing Content** | Multi-bay panelboards, bus schedules & breaker states | Process manifolds, valve stations & flow branches | Air-handling distribution trunks & damper zones | Multi-span truss elevations, chords & member schedules |
| **Tier Ladder** | `T0` single-sheet → `T3` 3-sheet + rotated RFI | `T0` single-sheet → `T3` 3-sheet + rotated RFI | `T0` single-sheet → `T3` 3-sheet + rotated RFI | `T0` single-sheet → `T3` 3-sheet + rotated RFI |

> **Scope of Commercial Disclosure.** This external research report documents the complete model adaptation recipe, open-source `vLLM`/PyTorch serving flags, cross-engine parity diagnostics, statistical protocols, and task-level outcomes, while omitting proprietary procedural schematic generation algorithms, anti-shortcut synthesis rules, and internal verifier threshold constants.

---

## 2. Deterministic Process Verification and Phase 1–2 Training Mechanics

### 2.1 Five-Axis Deterministic Rust Verifier

At episode termination, a compiled deterministic Rust verifier evaluates both the submitted engineering values and the tool-execution ledger recorded by the environment (non-normalized bounding-box requests outside `[0, 1]⁴` are rejected and tallied as invalid tool calls):

1. **Tool-Budget Discipline (`G_budget`):** Enforces per-tier call ceilings across visual inspection, document search, and document reads to block exhaustive brute-force sweeping.
2. **Visual Evidence Localization (`r_vis ∈ [0, 1]`):** Measures the fraction of required visual cues—governing margin stamps, equipment target zones (`390` total target zones across the `260` evaluation tasks), and `90°`-transposed `T3` field-change stamps—inspected at sufficient zoom, target containment, bounded crop-area ratio, and required modulo-`360°` rotation. *Target-Zone Task Pass (`/260`)* counts episodes satisfying all required equipment-zone visual checks on a task, while *Per-Target Zone Rate (`/390`, PDF Appendix Table 6)* counts individual zone hits.
3. **Archive Retrieval (`r_srch ∈ [0, 1]`):** Verifies retrieval of the governing specification and applicable field revision documents.
4. **Causal Interleaving Order (`r_intl ∈ [0, 1]`):** Enforces required investigative precedence (inspecting drawing stamps before retrieving corresponding archive specifications, and reading governing rules before completing dependent zone audits).
5. **Intermediate Sub-Answers (`r_sub ∈ [0, 1]`) & Final Calculation (`r_fin ∈ {0, 1}`):** Grades governing identifiers, anomaly counts, and exact final numeric engineering totals independently.

**Strict vs. Guarded Partial Reward Structure:** Binary strict pass (`R_strict = 1` iff `¬G_budget ∧ r_vis = r_srch = r_intl = r_sub = r_fin = 1`, else `0`) awards credit exclusively for complete procedural and numerical correctness. Guarded partial shaping gates positive credit on budget compliance and non-zero visual and archive grounding while keeping incomplete trajectories strictly below `1`:

```
R_partial(τ) = 1                                         if strict_pass(τ)
             = 0                                         if G_budget ∨ r_vis = 0 ∨ r_srch = 0
             = Φ(r_fin, r_sub, r_vis, r_srch, r_intl)    otherwise, in [0, 1)
```

where `Φ` combines a convex outcome term over `(r_fin, r_sub)` with bounded monotone process multipliers over `(r_vis, r_srch, r_intl)`. This shapes intermediate RL progress without permitting ungrounded guesses (`r_vis = 0` or `r_srch = 0`) to earn positive reward, though dense partial credit does not guarantee immunity to local procedural plateaus.

### 2.2 Training Phase 1 (SFT) and Phase 2 (Online GRPO) Loss & KL Mechanics

- **Training Phase 1 (Multimodal SFT):** Rank-64 (`α = 128`) LoRA [5] adapters (`584` fp32 weight tensors; §3) under a Hermes JSON tool-use chat template for `2` epochs (`lr = 1.5e-4`, `max_seq_len = 8192`). Multi-turn trajectories with four-image sliding windows span multiple causal sub-passes; summed cross-entropy is normalized by `total_traj_active_tokens × grad_accum` and stepped every `grad_accum = 4` trajectories (`400 × 2 / 4 = 200` optimizer steps).
- **Training Phase 2 (Colocated Online GRPO):** Dynamic `vLLM 0.35.0` rollout serving and PyTorch `bfloat16` learner updates share a single 80–96 GB GPU (`π_ref = π_SFT`, dropout disabled). Each optimizer step samples `grad_accum = 4` scheduled tasks (`T1:1, T2:1, T3:2`) at `G = 8` rollouts/task (`T = 0.80`). Each active group `g`'s sum-reduced clipped policy + KL loss is divided by `max(1, N_tok,g) × grad_accum`, matching DAPO's group-active-token normalization while fixed division by `grad_accum = 4` prevents skipped zero-variance (`σ = 0`) groups from rescaling remaining group gradients.
- **Operational Telemetry:**
  1. *Feedback Sparsity:* `1W-Strict` skipped `45.8%` (`183/400`) zero-variance groups vs. `17.3%` (`69/400`) in `1W-Partial` and `6.4%` (`25/388`) in `2W-Partial`, yet bundling `4` task-groups per step kept `97/100` `1W-Strict` optimizer steps active.
  2. *Tail-Token `k3` KL Spikes:* `2W` Attempt 1 using unclamped Schulman `k3` [11] aborted at Step 66 (`mean_kl = 4.4094 > 0.60`). Clamping per-token log-ratios `Δ_t ∈ [−10, 10]` and `k3(t) ≤ 10.0` upon resuming from Step 50 bounded logged turn-mean `k3` below `0.0609` through Step 97 (pre-restart Steps 1–50 max `0.1524` at Step 43).

---

## 3. Verification Audit Stage 1: Cross-Engine Parity & Vision-LoRA Materiality

Because unqualified LoRA `target_modules` (`q_proj, k_proj, v_proj, o_proj, gate_proj, up_proj, down_proj`) match linear projections in both sub-networks of `Qwen2.5-VL-7B-Instruct`, all Phase 1–2 checkpoints trained and saved **`584` fp32 LoRA tensors**: `392` in the 28-layer language decoder plus **`192` in the 32-layer ViT MLP blocks** (`visual.blocks.[0-31].mlp.{gate,up,down}_proj`). Launching `vLLM 0.35.0` with `--enable-lora` alone (Arm 3) logged `130` `PunicaWrapper` [6] visual-weight ignore warnings per server boot.

Audit Stage 1 executed a preregistered, hash-locked cross-engine protocol across `16` diagnostic tasks (`40` turns; `2,320–2,321` completion tokens) on RTX PRO 6000 Blackwell (96 GB), comparing **Arm 1** (HF PyTorch Full `584`), **Arm 2** (HF PyTorch LM-Only `392`), **Arm 3** (`vLLM --enable-lora`), **Arm 4a** (`vLLM` offline `fp32 → bfloat16` merge), and **Arm 4b** (`vLLM` unmerged `--enable-lora --enable-tower-connector-lora`). Preregistered `PASS` required `mean |Δ log p| ≤ 0.05`, `p95 |Δ log p| ≤ 0.15`, median probability ratio `∈ [0.97, 1.03]`, and argmax agreement `≥ 97.0%`.

**Table 2:** Audit Stage 1 Cross-Engine Parity & ViT-LoRA Materiality (`40` Turns, `2,320–2,321` Tokens; `g` = Turn-1 greedy crop-argument divergences `/16`). Columns 4–8 report top-`K=64` lumped KL lower bounds and preregistered parity verdicts.

| Checkpoint | `vis_rel_l2` (`cos`) | `max \|Δlogit\|` (HF / vLLM `g`) | 1 vs 4b-static | 1 vs 4b-dyn | 1 vs 4a-merge | 1 vs 3-default | 2 vs 3-default |
|---|---|---|---|---|---|---|---|
| `SFT-1W` | `1.0622 (.686)` | `14.20 (13/16 \| 13/16)` | **PASS** (`.0026, g=0`) | **PASS** (`.0025, g=1`) | INC (`.0096, g=1`) | INC (`.1030, g=13`) | **PASS** (`.0014, g=2`) |
| `1W-Partial` | `1.0561 (.687)` | `15.94 (13/16 \| 13/16)` | **PASS** (`.0019, g=3`) | **PASS** (`.0051, g=4`) | INC (`.0055, g=3`) | FAIL (`.1153, g=13`) | **PASS** (`.0026, g=1`) |
| `SFT-2W` | `0.9466 (.740)` | `12.50 (13/16 \| 14/16)` | **PASS** (`.0038, g=2`) | **PASS** (`.0063, g=3`) | **PASS** (`.0060, g=3`) | INC (`.0643, g=13`) | **PASS** (`.0012, g=4`) |
| `2W-Step90` | `0.9558 (.741)` | `14.38 (13/16 \| 12/16)` | **PASS** (`.0029, g=1`) | **PASS** (`.0043, g=2`) | **PASS** (`.0038, g=2`) | INC (`.0790, g=12`) | **PASS** (`.0018, g=5`) |

Stage 1 established three actionable serving requirements for colocated multimodal RLVR:
1. **Unmerged Tower LoRA Beats Offline `bfloat16` Merging:** Arm 4b (`0` `PunicaWrapper` ignores, `8/8` HTTP 200 dynamic reloads via `/v1/load_lora_adapter`) avoids the `6.9%–9.0%` ViT representation rounding drift caused by merging `fp32` LoRA weights into `bfloat16` base weights (Arm 4a, isolated via pure-`fp32` merge control at `vis_rel_l2 = 1.73 × 10⁻⁵`).
2. **`--generation-config vllm`:** Prevents `vLLM` from silently applying Qwen's upstream `repetition_penalty = 1.05`.
3. **Pre-`<tool_call>` Serializer Alignment:** Passing exact chat-template formatting resolves a double-newline (token `271`) vs. single-newline (token `198`) discrepancy (`40/40` turns aligned).

---

## 4. Verification Audit Stage 2: Controlled Serving vs. Training Contrasts

Audit Stage 2 executed `65` controlled suite evaluations on NVIDIA A100-SXM4-80GB: `35` Stage 2A suites (`Base` + six Full `584`-tensor checkpoints under Arm 4b, `punica_ignore=0`) and `30` Stage 2B suites (six projected `392`-tensor Controlled LM-Only checkpoints without `--enable-tower-connector-lora`, `punica_ignore=130` visual / `0` LM), all under identical greedy decoding (`T=0.0`, `rp=1.00`, `--generation-config vllm`), compared alongside the `35` Historical Arm 3 scorecards (`rp=1.05`).

**Table 3:** Audit Stage 2 Controlled Endpoint Matrix (`260` Engineering Tasks + `150` DocVQA Controls).

| Checkpoint | Serving Mode | Suite A (`/80`) | Suite B (`/60`) | B2+B3 (`/120`) | All Eng (`/260`) | Mean `R` | Zone Framing (`/260`) | DocVQA Cont. / Exact (`/150`) |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| `Base` | `hist (1.05)` | `0 (0.0%)` | `0 (0.0%)` | `0 (0.0%)` | `0 (0.0%)` | `.0078` | `1 (0.4%)` | `137 (91.3%) / 129 (86.0%)` |
| `Base` | `full (1.00)` | `0 (0.0%)` | `0 (0.0%)` | `0 (0.0%)` | `0 (0.0%)` | `.0016` | `0 (0.0%)` | `134 (89.3%) / 131 (87.3%)` |
| `SFT-1W` | `hist (1.05)` | `46 (57.5%)` | `0 (0.0%)` | `2 (1.7%)` | `48 (18.5%)` | `.3518` | `71 (27.3%)` | `139 (92.7%) / 132 (88.0%)` |
| `SFT-1W` | `lmonly (1.00)` | `47 (58.8%)` | `0 (0.0%)` | `2 (1.7%)` | `49 (18.8%)` | `.3421` | `72 (27.7%)` | `136 (90.7%) / 134 (89.3%)` |
| `SFT-1W` | **`full (4b)`** | **`63 (78.8%)`** | **`2 (3.3%)`** | **`7 (5.8%)`** | **`72 (27.7%)`** | **`.4830`** | **`120 (46.2%)`** | **`135 (90.0%) / 133 (88.7%)`** |
| `1W-Partial` | `hist (1.05)` | `50 (62.5%)` | `0 (0.0%)` | `2 (1.7%)` | `52 (20.0%)` | `.3573` | `77 (29.6%)` | `138 (92.0%) / 131 (87.3%)` |
| `1W-Partial` | `lmonly (1.00)` | `48 (60.0%)` | `0 (0.0%)` | `2 (1.7%)` | `50 (19.2%)` | `.3552` | `74 (28.5%)` | `136 (90.7%) / 134 (89.3%)` |
| `1W-Partial` | **`full (4b)`** | **`65 (81.3%)`** | **`2 (3.3%)`** | **`8 (6.7%)`** | **`75 (28.8%)`** | **`.4898`** | **`132 (50.8%)`** | **`134 (89.3%) / 132 (88.0%)`** |
| `1W-Strict` | `hist (1.05)` | `49 (61.3%)` | `0 (0.0%)` | `3 (2.5%)` | `52 (20.0%)` | `.3620` | `81 (31.2%)` | `139 (92.7%) / 132 (88.0%)` |
| `1W-Strict` | `lmonly (1.00)` | `49 (61.3%)` | `0 (0.0%)` | `2 (1.7%)` | `51 (19.6%)` | `.3599` | `79 (30.4%)` | `136 (90.7%) / 134 (89.3%)` |
| `1W-Strict` | **`full (4b)`** | **`62 (77.5%)`** | **`1 (1.7%)`** | **`14 (11.7%)`** | **`77 (29.6%)`** | **`.4963`** | **`130 (50.0%)`** | **`134 (89.3%) / 132 (88.0%)`** |
| `SFT-2W` | `hist (1.05)` | `33 (41.3%)` | `6 (10.0%)` | `0 (0.0%)` | `39 (15.0%)` | `.3285` | `57 (21.9%)` | `136 (90.7%) / 128 (85.3%)` |
| `SFT-2W` | `lmonly (1.00)` | `32 (40.0%)` | `6 (10.0%)` | `0 (0.0%)` | `38 (14.6%)` | `.3465` | `56 (21.5%)` | `136 (90.7%) / 131 (87.3%)` |
| `SFT-2W` | **`full (4b)`** | **`62 (77.5%)`** | **`46 (76.7%)`** | **`3 (2.5%)`** | **`111 (42.7%)`** | **`.5938`** | **`161 (61.9%)`** | **`132 (88.0%) / 127 (84.7%)`** |
| `2W-Step50` | `hist (1.05)` | `42 (52.5%)` | `6 (10.0%)` | `1 (0.8%)` | `49 (18.8%)` | `.3857` | `81 (31.2%)` | `137 (91.3%) / 129 (86.0%)` |
| `2W-Step50` | `lmonly (1.00)` | `42 (52.5%)` | `6 (10.0%)` | `0 (0.0%)` | `48 (18.5%)` | `.3761` | `80 (30.8%)` | `135 (90.0%) / 130 (86.7%)` |
| `2W-Step50` | **`full (4b)`** | **`60 (75.0%)`** | **`45 (75.0%)`** | **`7 (5.8%)`** | **`112 (43.1%)`** | **`.6126`** | **`167 (64.2%)`** | **`133 (88.7%) / 128 (85.3%)`** |
| `2W-Step90` | `hist (1.05)` | `43 (53.8%)` | `7 (11.7%)` | `2 (1.7%)` | `52 (20.0%)` | `.3992` | `91 (35.0%)` | `136 (90.7%) / 128 (85.3%)` |
| `2W-Step90` | `lmonly (1.00)` | `44 (55.0%)` | `6 (10.0%)` | `1 (0.8%)` | `51 (19.6%)` | `.4038` | `87 (33.5%)` | `137 (91.3%) / 130 (86.7%)` |
| `2W-Step90` | **`full (4b)`** | **`61 (76.3%)`** | **`45 (75.0%)`** | **`8 (6.7%)`** | **`114 (43.8%)`** | **`.6203`** | **`169 (65.0%)`** | **`133 (88.7%) / 127 (84.7%)`** |

### 4.1 Main Finding: Controlled Vision-Tower Serving Lift (Full 584 minus LM-Only 392)

Between Historical Arm 3 (`rp=1.05`) and Controlled LM-Only (`rp=1.00`), overall `260`-task strict pass shifted by only `−0.8` to `+0.4 pp` across all six LoRA checkpoints (`0.0 pp` on Base), ruling out `repetition_penalty=1.05` or GPU hardware differences as the driver of historical underperformance. Holding A100-80GB hardware and `rp=1.00` decoding strictly fixed, activating the `192` trained ViT MLP LoRA tensors produces large, cluster-robust improvements at every checkpoint:

- **Seed-Family Cluster Uncertainty:** Resampling the `65` seed families within domain across `20,000` bootstrap draws yields a pooled 6-checkpoint serving lift of **`+17.6 pp`** with seed-family 95% CI **`[+14.5, +20.8 pp]`** (`+288/−14` discordant pairs). At `2W-Step90`, enabling the vision adapter raises strict pass by **`+24.2 pp`** (`51/260 → 114/260`, `+63/−0`, task McNemar `p = 2.17 × 10⁻¹⁹`, seed-family sign-flip `p = 2.33 × 10⁻¹⁰`, seed-family 95% CI `[+19.6, +28.9 pp]`).
- **Resolving the Apparent Two-Domain Regression on Panels:** Under LM-Only serving, adding a second training domain appeared to degrade Suite A electrical panels from `47/80` (`58.8%`, `SFT-1W`) to `32/80` (`40.0%`, `SFT-2W`) while reaching only `6/60` (`10.0%`) on Suite B piping. Under Full Arm 4b serving, `SFT-1W` (`63/80 = 78.8%`) and `SFT-2W` (`62/80 = 77.5%`) achieve near-identical Suite A accuracy while `SFT-2W` jumps **`+66.7 pp` on Suite B piping** (`6/60 → 46/60 [76.7%]`, `+40/−0`; Target-Zone Framing `+86.7 pp`).

**Table 4:** Separating Serving Contrasts (Fixed Checkpoint, `LM-Only → Full 4b`) from Training Contrasts (Fixed Serving, `SFT → GRPO`) at Matched `rp=1.00`.

| Contrast Type | First → Second Condition (`rp=1.00`) | Scope (`N`, Fam.) | Passes | Δ Rate | Gain / Loss | Task `p` / Family `p` |
|---|---|---|---:|---:|---:|---:|
| **Serving\*** | `2W-Step90: LM-Only → Full 4b` | All (`260, 65`) | **`51 → 114`** | **`+24.2 pp`** | **`+63 / −0`** | **`2.2e-19 / 2.3e-10`** |
| **Serving** | `2W-Step90: LM-Only → Full 4b` | B2+B3 (`120, 30`) | `1 → 8` | `+5.8 pp` | `+7 / −0` | `.0156 / .0156` |
| **Serving** | `SFT-2W: LM-Only → Full 4b` | All (`260, 65`) | `38 → 111` | `+28.1 pp` | `+74 / −1` | `<1e-15 / <1e-9` |
| **Train (LM)** | `SFT-2W → 2W-Step90 (LM-Only)` | All (`260, 65`) | `38 → 51` | `+5.0 pp` | `+14 / −1` | `.00098 / .0137` |
| **Train (Full)** | `SFT-2W → 2W-Step90 (Full 4b)` | All (`260, 65`) | `111 → 114` | `+1.2 pp` | `+5 / −2` | `.4531 / .4531` |
| **Train (Full)** | `SFT-2W → 2W-Step90 (Full 4b)` | B2+B3 (`120, 30`) | `3 → 8` | `+4.2 pp` | `+5 / −0` | `.0625 / .0625` |
| **Train (Full)** | `SFT-1W → 1W-Strict (Full 4b)` | B2+B3 (`120, 30`) | `7 → 14` | `+5.8 pp` | `+8 / −1` | `.0391 / .0938` |
| **Train (Full)** | `SFT-1W → 1W-Partial (Full 4b)` | B2+B3 (`120, 30`) | `7 → 8` | `+0.8 pp` | `+3 / −2` | `1.000 / 1.000` |
| **Train (Full)** | `1W-Partial → 1W-Strict (Full 4b)` | All (`260, 65`) | `75 → 77` | `+0.8 pp` | `+8 / −6` | `.7905 / .8281` |

*\*Step 90 was selected during Stage 2 analysis; only Stage 1 was preregistered prior to execution. The six-checkpoint pooled lift (`+17.6 pp`) provides supporting evidence across all saved checkpoints.*

### 4.2 Reassessing Phase 2 GRPO Under Fixed Serving & External DocVQA Control

1. **Differential Training Lift Across Serving Regimes (Plausible Hypotheses, Not Causally Isolated):** Under Controlled LM-Only serving (matching the vision-dropped `vLLM` rollout regime active during Phase 2), 2-world GRPO (`SFT-2W → 2W-Step90`) improved strict pass by `+5.0 pp` (`38/260 → 51/260`, `+14/−1`, family `p = 0.0137`). Under Full Arm 4b serving, `SFT-2W` already solved `108/140` (`77.1%`) in-domain tasks vs. `106/140` (`75.7%`) at `2W-Step90`, yielding `+1.2 pp` overall (`111 → 114`, `p = 0.4531`; mean partial reward `0.5938 → 0.6203`, `r_fin` `53.1% → 57.7%`). Separating rollout-policy mismatch from high full-vision SFT baselines requires controlled GRPO runs toggling `--enable-tower-connector-lora` during rollouts.
2. **Exploratory Unseen-Discipline Transfer (Suites B2+B3):** Under Full Arm 4b on held-out HVAC and structural trusses (`120` tasks, `30` families), `2W-Partial` moved from `3/120` to `8/120` (`+4.2 pp`, `p = 0.0625`) and `1W-Strict` moved from `7/120` to `14/120` (`+5.8 pp`, task `p = 0.0391`, family `p = 0.0938`) vs. `7/120 → 8/120` in `1W-Partial` (`p = 1.000`). These single-seed contrasts motivate formal multi-seed factorial testing of strict vs. partial process rewards under on-policy full-vision rollouts.
3. **External `DocVQA-150` Control (Suite C):** Across all six Full Arm 4b checkpoints, `DocVQA-150` containment spans `88.0%–90.0%` (`−1.3` to `+0.7 pp` vs. controlled Base `89.3%`; individual McNemar `p ≥ 0.289` vs. LM-Only) and normalized exact match spans `84.7%–88.7%` (vs. Base `87.3%`). A question-level paired sign-flip test across all six pairs gives `p = 0.1650` (95% CI `[−3.9, +0.3 pp]`).

> **Summary Decision Boundary:** Restoring the `192` trained ViT MLP LoRA tensors in `vLLM` via unmerged `--enable-tower-connector-lora` (Arm 4b) delivers a large, cluster-robust serving gain (`+24.2 pp` at `2W-Step90`, family `p = 2.3 × 10⁻¹⁰`; `+17.6 pp` across all six checkpoints). Under full vision, historical off-policy GRPO checkpoints show exploratory held-out gains (`+4.2 pp` in `2W-Partial`; `+5.8 pp` in `1W-Strict`) that require multi-seed on-policy replication. All rewards used the same deterministic Rust verifier; no LLM judge was used.

---

## 5. Limitations, Provenance, and Hardware Disclosures

1. **Off-Policy ViT Rollouts & Single Training Seed:** Historical Phase 2 rollouts omitted `--enable-tower-connector-lora` while PyTorch updated all `584` LoRA tensors, and each training condition executed a single training seed (`2W-Partial` preempted at Step 98; last scheduled checkpoint Step 90 evaluated). Isolating reward-structure and domain-breadth interactions requires multi-seed on-policy Arm 4b GRPO across broader unseen transfer disciplines.
2. **Synthetic Benchmark Scope & Provenance:** All four engineering suites were generated programmatically using deterministic Python and Rust code with zero generative-AI asset synthesis and zero overlap with external datasets (`DocVQA-150` [10] serves solely as an external evaluation control). This study does not validate 7B models for operational safety-critical engineering sign-off.

**Table 5:** Hardware, Software Stack, and Execution Summary Across Training Phases and Verification Audits.

| Phase / Audit Stage | Accelerator Hardware | Adapter / Serving Configuration | Execution Details |
|---|---|---|---|
| Base & 1W Supervised (`SFT-1W`) | RTX PRO 6000 Blackwell (96 GB) | Rank-64 LoRA (`584` fp32 tensors) | `400` trajectories, `2` epochs (`200` steps) |
| 1W Partial & Strict GRPO | RTX PRO 6000 Blackwell (96 GB) | Colocated `vLLM` + PyTorch `bf16` | `100` steps each × `32` rollouts/step |
| 2W Supervised (`SFT-2W`) | RTX PRO 6000 / A100 (80 GB) | Rank-64 LoRA (`584` fp32 tensors) | `400` trajectories (`200` Panel + `200` Piping) |
| 2W GRPO (Steps 1–50; 51–97) | RTX PRO 6000 → A100 SXM4 (80 GB) | Resumed from Step 50 w/ clamped `k3` | Step 50 & Step 90 checkpoints evaluated |
| Audit Stage 1 (Cross-Engine Parity) | RTX PRO 6000 Blackwell (96 GB) | HF Arms 1–2 vs. `vLLM` Arms 3, 4a, 4b | Preregistered `16`-task, `2,321`-token gate |
| Audit Stage 2 (`65` Controlled Suites) | NVIDIA A100-SXM4 (80 GB) | Stage 2A Full (`584`) vs. 2B LM-Only (`392`) | `T=0.0`, `rp=1.00` (`65` new suites + `35` hist. `rp=1.05` = `100` total scorecards) |

*Pinned software environment:* `Python 3.13.18`, `PyTorch 2.14.0+cu130`, `Transformers 5.24.1`, `PEFT 0.22.0`, and `vLLM 0.35.0`. AI tools assisted with software engineering, diagnostic analysis, statistical scripting, plotting, editing, and typesetting; the authors take full responsibility for experimental design, verification criteria, execution, and interpretation.

---

## Appendix A. Validated Open-Source `vLLM` Serving Recipe (`vLLM 0.35.0`, Arm 4b)

To reproduce full `584`-tensor (ViT MLP + Language Decoder) dynamic LoRA serving on `Qwen2.5-VL-7B-Instruct` without `PunicaWrapper` visual-weight omission, offline `bfloat16` merge drift, or upstream `repetition_penalty=1.05` overrides:

```bash
vllm serve Qwen/Qwen2.5-VL-7B-Instruct \
  --host 127.0.0.1 --port 8000 --dtype bfloat16 \
  --max-model-len 16384 --enable-lora --enable-tower-connector-lora --max-lora-rank 64 --max-loras 6 \
  --chat-template <HERMES_TOOL_TEMPLATE.jinja> --trust-request-chat-template \
  --enable-auto-tool-choice --tool-call-parser hermes --generation-config vllm \
  --limit-mm-per-prompt '{"image":4,"video":0}' --mm-processor-kwargs '{"min_pixels":3136,"max_pixels":1003520}' \
  --max-num-batched-tokens 16384 --gpu-memory-utilization 0.85 \
  --lora-modules <ADAPTER_ALIAS>=<UNMERGED_FP32_ADAPTER_DIR>
```

Verify at server startup that `PunicaWrapper` logs zero ignored visual weights and that pre-`<tool_call>` assistant history serializes with single-newline token `198` matching PyTorch training tokenization. Controlled LM-Only baselines omit `--enable-tower-connector-lora` and serve language-projected `392`-tensor adapters at `temperature=0.0`, `repetition_penalty=1.00`.

*Full extended per-tier breakdown (Table 6), sub-domain serving contrasts (Table 7), and Figures 1–3 appear in the [PDF edition](./04-project-laura-vision-tower-lora-disentanglement.pdf).*

---

## References

1. Z. Shao et al. *DeepSeekMath: Pushing the Limits of Mathematical Reasoning in Open Language Models.* arXiv:2402.03300, 2024.
2. DeepSeek-AI. *DeepSeek-R1: Incentivizing Reasoning Capability in LLMs via Reinforcement Learning.* Technical Report, 2025.
3. Q. Yu et al. *DAPO: An Open-Source LLM Reinforcement Learning System at Scale.* arXiv:2503.14476, 2025.
4. Z. Liu et al. *Understanding R1-Zero-Like Training: A Critical Perspective (Dr. GRPO).* COLM (arXiv:2503.20783), 2025.
5. E. J. Hu et al. *LoRA: Low-Rank Adaptation of Large Language Models.* arXiv:2106.09685, 2021.
6. L. Chen et al. *Punica: Multi-Tenant LoRA Serving.* MLSys, 2024.
7. Qwen Team. *Qwen2.5-VL Technical Report.* arXiv:2502.13923, 2025.
8. Z. Zheng et al. *DeepEyes: Incentivizing "Thinking with Images" via Reinforcement Learning.* arXiv:2505.14362, 2025.
9. Y. Jung, J. Fu, and M. Golparvar-Fard. *DrawingVQA: A Real-World Benchmark for Multi-Depth Visual–Textual Reasoning on Construction Drawings.* arXiv:2607.15418, 2026.
10. M. Mathew, D. Karatzas, and C. V. Jawahar. *DocVQA: A Dataset for VQA on Document Images.* WACV (arXiv:2007.00398), 2021.
11. J. Schulman. *Approximating KL Divergence (`k3` unbiased non-negative estimator).* Technical Note, 2020.
