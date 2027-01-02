# Extreme MoE Pruning Under Sovereign Agentic RLVR: Exact Zero-Drift Physical Slicing, Looped-Core Multi-Turn Collapse, Post-Slice Healing, and a 594B-to-Single-GPU Blueprint

**Technical Report EFM-TR-22** · **English for Machines (Julie Sovereign RLVR Lineage)**  
**Date:** January 1, 2027  
**Author:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`), English for Machines  
**Artifacts & Reproducibility:** [DOI `10.5281/zenodo.25904287`](https://doi.org/10.5281/zenodo.25904287) · [Storefront & Open Benchmarks](https://github.com/ICodeService4u/english-for-machines) · [Zenodo DOI Registry](./zenodo_dois.json) · [PDF Version](./22-extreme-moe-pruning-looped-rlvr-healing-594b-blueprint.pdf)

---

## Abstract

Extreme Mixture-of-Experts (MoE) pruning methods such as **PURGE** (`arXiv:2612.50731v1`, Berdichevsky et al., December 31, 2026) report dramatic zero-retrain retention on static math benchmarks—retaining `89.2%` on AIME 2026 versus `0.4%` for REAP when removing `75%` of routed experts (`384 → 96`) from a non-looped `594B` MoE (`Inkling-2-Small`). Whether "prune and ship" holds when transferred zero-shot to a **looped**, smaller-reservoir `28B` MoE (`thinkingmachines/Inkling-2-Mini-Base`: `24` text layers with `12` middle layers looped `3×`, `E = 128` routed experts, `K = 8`) running **strict-binary compiled-Rust multi-turn agentic RLVR** remained untested.

We execute a controlled, two-phase empirical evaluation on a single `96 GB` `NVIDIA RTX PRO 6000 Blackwell Server Edition` GPU (`13,469.1 s` / `3.74 h` total across `12` matrix arms; `234` matrix rollouts [`180` uniquely executed across `9` distinct arms plus `54` bit-identical mask-hash-deduplicated `α = 0.05` alias entries], `100%` forensically audited; `100%` clean-room procedural synthesis with `0` external LLM API calls, `0` closed-model teachers, and `$0.00` per-rollout judge API cost):

1. **Exact Zero-Drift Physical Slicing & 24/24 Layer Calibration Dominance (Phase 1, `11` Arms):** Across `14,338` clean-room reasoning tokens and all `24` MoE layers, PURGE beat REAP on **`24 / 24` layers at every sparsity**, lowering median exact rerouted layer-reconstruction loss by **`69.2%`** at `M = 64` (`50.0%` pruned), **`75.3%`** with LoRA-attached calibration (`M = 64`), **`69.0%`** at `M = 48` (`62.5%` pruned), and **`63.9%`** at `M = 32` (`75.0%` pruned). Physical tensor slicing (including `e_score_correction_bias` router buffers and 2-argument soft-capped SwiGLU projections) achieved **`0.000000`** masked-vs.-sliced logit/log-probability drift and `1.0000` exact argmax match across all `10 / 10` Phase 1 sliced arm entries (`7` unique sliced masks plus `3` bit-identical `α = 0.05` aliases, and independently re-verified in Phase 2) while leaving attention-tower PEFT LoRA weights completely untouched.
2. **VRAM Reduction & `24K` Context Unlock:** Under our PEFT LoRA-attached evaluation harness, physical slicing cut BF16 weight footprint from **`49.27 GiB`** (`M = 128`, where LoRA-attached `24K` prefill OOMs) down to **`26.48 GiB`** (`-46.3%` at `M = 64`, unlocking **`24K` context** at `81.70 GiB` prefill / `51.59 GiB` decode), **`20.95 GiB`** (`-57.5%` at `M = 48`, fitting a `24 GB` GPU in BF16—where `PURGE M = 48` **passed** `EFM-TR-04` serving parity at `0.0372` mean `|Δ log p|` while `REAP M = 48` **failed** at `0.0668`), and **`15.25 GiB`** (`-69.0%` at `M = 32`, fitting a `16 GB` GPU in BF16).
3. **Zero-Retrain Multi-Turn Agentic Collapse on a `3×`-Looped Core:** Despite dominating layer-level reconstruction, zero-retrain transfer of our untouched text champion (`merged_r12_r18_linear`, unpruned `8 / 18 = 44.44%`, verified identically on both `r0` and `r1` for `16 / 36`) collapsed on multi-turn enterprise tool workflows (`records`: **`6 / 6 → 0 / 6`** across every pruned arm, failing on Turn 3 via `repetition_loop` or `truncated_tool_call`). At `M = 64`, LoRA-attached PURGE retained **`3 / 18` (`16.67%`, `3×` REAP's `1 / 18 = 5.56%`)** and raw-base PURGE retained `2 / 18` (`11.11%`, `2×` REAP), while all `M = 48` and `M = 32` zero-shot arms scored `0 / 18`. We also isolated a concrete BPE tokenizer edge case: because `</think>` splits across subword tokens in `Inkling-2-Mini-Base`, single-token closing-tag matching saw `0` boundary tokens and produced bit-identical masks for `α = 0.01` and `α = 0.05`.
4. **Post-Slice RLVR Healing Beat Unpruned `M = 128` on Single-Turn Proofs at Half the VRAM (Phase 2):** Running a brief post-slice healing pass directly on physically sliced `PURGE M = 64` (`26.48 GiB`: `16` clean-room oracle SFT steps + `24` strict-binary Deficit Round-Robin `Dr. GRPO` steps, `0` NaNs, `mean kl_k3 = 0.0221`, `max kl_k3 = 0.0738`) lifted overall held-out accuracy **`2.5×`** (`2 / 18 → 5 / 18 = 27.78%`, `5.0×` `REAP M = 64`, exact McNemar `p = 0.5078` vs. unpruned `8 / 18`). Crucially, on the **single-turn formal-math and cybersecurity proof subset (`n = 12`)**, healed `PURGE M = 64` scored **`5 / 12` (`41.67%`)**—outperforming the unhealed unpruned `49.27 GiB` `M = 128` champion (`2 / 12 = 16.67%`, **`+25.00 pp`**, `both = 2, cand_only = 3, ref_only = 0`, exact McNemar `p = 0.2500`), including `3 / 6` `cyber_proto`, `1 / 3` `formal_math`, and `1 / 3` `prove_or_disprove` (the only arm in the entire `12`-arm study to solve `prove_or_disprove`). Multi-turn `records` recovered `run_python` execution (`0 / 6 → 4 / 6` invoking `run_python`) but hit `max_turns = 6` without finalizing (`0 / 6`), and Phase 2's pre- and post-heal `EFM-TR-04` probes failed (`0.0603` pre-heal `> 0.05`), so our strict **Gate 4** rule kept pruning **opt-in (`default = false`)** on looped `Inkling-2-Mini-Base`.
5. **Why Non-Looped `594B` `Inkling-2-Small` Is Structurally Ideal (CPU-Only Blueprint):** Analyzing `thinkingmachines/Inkling-2-Small`'s published architecture (`48` **non-looped** layers, `E = 384` routed experts, native `NVFP4`, `587.1B` MoE / `592.2B` text / `~594B` total) explains the gap: zero `3×`-loop residual compounding plus a `3×` wider expert reservoir per layer. A single streaming forward-pass calibration (`8×` H100/H200/B200 for `~0.8–2.5 h`, estimated `~$24–$78` one-time) permanently slices `317.1 GiB` NVFP4 down to **`M = 64` (`60.8 GiB` weights, `~70.8 GiB` runtime)** or **`M = 48` (`48.0 GiB` weights, `~56.2 GiB` runtime)**—fitting `594B`-class pretrained reasoning onto **one `96 GB` Blackwell GPU** for sovereign RLVR.

---

## 1. Motivation: Can Extreme MoE Pruning Replace Multi-GPU Infrastructure for Sovereign RLVR?

Our preceding twenty-one technical reports ([EFM-TR-01](./01-zero-gradient-at-the-frontier.md)–[EFM-TR-21](./21-breaking-4k-wall-disjoint-16k-eval-gate4-rejections.md)) established a complete single-GPU sovereign RLVR post-training stack on `thinkingmachines/Inkling-2-Mini-Base` (`28B` total parameters, `52.32 GiB` BF16 on disk / `49.27 GiB` loaded text-plus-router weights in bf16). In [EFM-TR-21](./21-breaking-4k-wall-disjoint-16k-eval-gate4-rejections.md), exact linear-memory tiled attention (`sdpa_tiled`) and chunked soft-capped `lm_head` scoring broke the `4K` context wall on a `96 GB` GPU (unlocking `16K` and `24K` prefill on raw base weights at `69.77 GiB`), yet loading an unpruned `128`-expert MoE with active PEFT LoRA training buffers still overflows `24K` prefill on `96 GB`—and completely precludes fitting larger `~600B`-class MoE checkpoints on one workstation GPU.

On December 31, 2026, Berdichevsky et al. introduced **PURGE** (`arXiv:2612.50731v1`), formulating MoE expert pruning as a **joint layer-reconstruction problem** rather than independent single-expert salience scoring (REAP):

1. **Streaming `K + 2` Quadratic Surrogate:** Captures exact pairwise expert interactions and post-pruning top-`K` rerouting residuals in a single forward pass per layer using an `E × E` FP64 quadratic form `Q`.
2. **Functional Token Weighting (Eq. 3):** Balances `<think>` vs. answer tokens and up-weights structural transition boundaries (`</think>`, `<answer>`, `\boxed{`, `<tool_call>`) by weight `α`.
3. **Two-Stage Discrete Optimization:** Spectral-shift PSD FISTA over the capped simplex (`∑ w_i = E - M`, `0 ≤ w_i ≤ 1`), followed by exact `O(1)` Gram-update greedy 1-for-1 swap refinement.

Crucially, because our Julie PEFT LoRA cartridges (`merged_r12_r18_linear`, etc.) attach exclusively to attention projections (`self_attn.{q,k,v,o}_proj`), **physically slicing the routed MoE expert tensors leaves every LoRA weight byte-for-byte intact**. That enables two clean empirical questions never previously tested under deterministic multi-turn RLVR:

- **Question 1 (Zero-Retrain Transfer):** Does PURGE preserve multi-turn compiled-verifier agentic capabilities on a `3×`-looped `128`-expert MoE (`Inkling-2-Mini-Base`) when physically sliced to `M ∈ {64, 48, 32}`?
- **Question 2 (Post-Slice RLVR Healing):** When zero-retrain transfer degrades, can a short, clean-room post-slice RLVR pass directly on the physically sliced `26.48 GiB` (`M = 64`) model recover—or surpass—unpruned performance at half the VRAM?

---

## 2. Experimental Protocol & Verification Discipline

All experiments ran on one `NVIDIA RTX PRO 6000 Blackwell Server Edition` (`97,887 MiB` VRAM, `94.97 GiB` usable PyTorch capacity) under four strict invariants:

- **Strict Split Disjointness:** Calibration (`32` traces, `14,338` tokens), held-out evaluation (`18` disjoint tasks across `records` [`6`], `cyber_proto` [`6`], `formal_math` [`3`], `prove_or_disprove` [`3`], `start_index = 4500`), Phase 2 oracle SFT (`16` tasks, `start_index = 5100`), and Phase 2 `Dr. GRPO` (`42`-task pool, `24` steps, `start_index = 5200`) were drawn from non-overlapping `INTERNAL_RL_POOL` ranges (`200M–499M` seeds). `PUBLIC_STOREFRONT` (`100M–199M`) seeds were strictly untouched.
- **Zero External Teachers & Zero LLM Judges:** `100%` clean-room procedural synthesis (`0` external LLM API calls, `0` closed-model distillation) graded exclusively by compiled Rust verifiers (`efmc`, `cyber_proto`, `factory_core`) at **`$0.00` per-rollout judge API cost**.
- **Exact Physical Slicing Verification:** Before any evaluation or training on a sliced arm, we verified masked-full-model vs. physically-sliced-model forward pass equivalence (`max_abs_logit_diff`, `mean_abs_logp_diff`, and exact argmax agreement) across all `24` MoE layers.
- **100% Raw-Trace Forensic Audit:** Every one of the **`234` matrix rollouts across `12` arms** (`180` uniquely executed rollouts across `9` distinct arms—`36` on unpruned `M = 128` verifying `8 / 18` identically on both `r0` and `r1`, `7 × 18 = 126` on unique Phase 1 pruned arms, and `18` on Phase 2 healed `M = 64`—plus `54` bit-identical mask-hash-deduplicated `α = 0.05` alias entries) was audited for `sorryAx`, non-standard Lean axioms, form faults, and tool-execution behavior. Across all **`29` matrix passes** (`27` uniquely executed passes plus `2` aliased `purge_m64_a05_zslora` passes), we confirmed **`0` `sorryAx`**, **`0` custom axioms**, **`0` form faults**, and **`0` runtime errors** (the `3` `used_sorry` counts recorded in Phase 2 summary telemetry occurred strictly on **failed** untouched-skeleton tasks that never cleared the initial `sorry` placeholder).

```text
+---------------------------------------------------------------------------------------------------+
|  TWO-PHASE SINGLE-GPU PURGE EVALUATION (1x 96 GB BLACKWELL · 3.74 h · 180 UNIQUE / 234 MATRIX)    |
+---------------------------------------------------------------------------------------------------+
|  PHASE 1 · 11-ARM ZERO-RETRAIN MATRIX (7,776.9 s · M in {128, 64, 48, 32} · PURGE vs. REAP)       |
|  - Calibration (14,338 tok): PURGE beat REAP on 24/24 layers (-69.2% to -75.3% median loss)       |
|  - Physical Slicing: 0.000000 exact logit/logp drift across all sliced masks; 24K ctx UNLOCKED    |
|  - Held-Out (n=18): M=128 8/18 -> PURGE M=64 LoRA-cal 3/18 (3x REAP 1/18); records 6/6 -> 0/6     |
|  - M=48: PURGE PASSES EFM-TR-04 (0.0372) while REAP FAILS (0.0668); all M=48/32 zero-shot 0/18    |
+------------------------------------------------+--------------------------------------------------+
                                                 |
                                                 v
+---------------------------------------------------------------------------------------------------+
|  PHASE 2 · POST-SLICE RLVR HEALING ON PHYSICALLY SLICED PURGE M=64 (26.48 GiB · 5,692.2 s)        |
|  - Stage 2A: 16 clean-room oracle SFT steps (0 NaNs, loss 0.3262 -> 0.2664 in 59.1 s)             |
|  - Stage 2B: 24 strict-binary DRR Dr. GRPO steps (group=4, kl_coef=0.0, mean kl_k3=0.0221)        |
|  - Stage 2C (n=18): 2/18 -> 5/18 (27.78%, 2.5x pre-heal, 5.0x REAP)                               |
|  - Single-Turn Proofs (n=12): 5/12 (41.67%) BEATS UNPRUNED M=128 2/12 (16.67%, +25.00 pp)         |
|  - Multi-Turn records (n=6): run_python recovered 0/6 -> 4/6, still 0/6 finalized at max_turns=6  |
+---------------------------------------------------------------------------------------------------+
```

---

## 3. Phase 1: 11-Arm Zero-Retrain Matrix on Looped `Inkling-2-Mini-Base`

### 3.1 Layer-Reconstruction Calibration & Tokenizer Edge Case

Table 1 reports exact rerouted layer-reconstruction error across all `24` MoE layers (`12` middle layers automatically traversed across all `3` loop folds during calibration) on `14,338` clean-room `INTERNAL_RL_POOL` tokens.

| Calibration Bank | Target `M` (Pruned) | PURGE / REAP Median Exact Layer-Loss Ratio | Error Reduction vs. REAP | Layers Beating REAP | Mean Stage-2 Swaps |
| :--- | :---: | :---: | :---: | :---: | :---: |
| Raw Base (`sha256=f964b842b1b1b49a`) | `M = 64` (`50.0%`) | **`0.3084`** | **`-69.2%`** | `24 / 24` | `12.92` |
| Raw Base (`sha256=f964b842b1b1b49a`) | `M = 48` (`62.5%`) | **`0.3100`** | **`-69.0%`** | `24 / 24` | `12.29` |
| Raw Base (`sha256=f964b842b1b1b49a`) | `M = 32` (`75.0%`) | **`0.3614`** | **`-63.9%`** | `24 / 24` | `9.71` |
| LoRA-Attached (`merged_r12_r18_linear`, `sha256=6b08babd1ffd763e`) | `M = 64` (`50.0%`) | **`0.2470`** | **`-75.3%`** | `24 / 24` | `12.04` |

Two subtle calibration findings emerged directly from the run logs:

1. **LoRA-Attached Calibration Matters:** Collecting routing statistics with the active attention LoRA attached shifted **`129` selected expert indices** across the `24` MoE layers relative to raw-base calibration, pushed median reconstruction error reduction from `-69.2%` to **`-75.3%`**, and produced the highest zero-shot held-out score (`3 / 18` vs. `2 / 18`).
2. **BPE Subword Splitting of `</think>` (`α = 0.01` vs. `α = 0.05`):** Because `Inkling-2-Mini-Base`'s BPE vocabulary splits `</think>` across multiple subword tokens rather than emitting a single special token, per-token string matching detected `0` closing-tag tokens and yielded **bit-identical expert masks** (`mask_sha256` identical) for `α = 0.01` and `α = 0.05` at `M = 64`, `M = 48`, and `M = 32`. Auto-deduplication by mask hash avoided redundant evaluation while highlighting an essential implementation requirement for future runs: boundary weighting MUST match multi-token `</think>` / `<tool_call>` spans over decoded character offsets rather than single token strings.

### 3.2 Footprint, Physical Slicing Drift, Long-Context Headroom & Held-Out Scoreboard

Table 2 consolidates all `12` matrix arms (`11` Phase 1 arms + Phase 2 healed `M = 64`). All paired comparisons use the exact same `18` disjoint held-out tasks (`rollout_idx = 0`, `k = 1`; unpruned `M = 128` scored `8 / 18` on `r0` and `8 / 18` on `r1`, `16 / 36 = 44.44%`, 95% Wilson CI `[29.54%, 60.42%]`).

| Arm | `M` | BF16 VRAM (`GiB`) | VRAM Delta | Masked-vs-Sliced Drift | `EFM-TR-04` (`mean abs Δ log p`) | `16K` / `24K` / `64K` | Overall (`18`) | Single-Turn (`12`) | `records` (`6`) | `formal_math` (`3`) | `prove_or_disprove` (`3`) | `cyber_proto` (`6`) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `unpruned_m128_lora` (`r0`/`r1`) | `128` | `49.27` | `0.0%` | N/A | PASS (`0.0373`) | PASS / OOM / OOM | **`8/18` (`44.4%`)** | `2/12` (`16.7%`) | **`6/6`** | `1/3` | `0/3` | `1/6` |
| `purge_m64_a05_loracal` | `64` | `26.65` | `-45.9%` | `0.000000` PASS | PASS (`0.0487`) | PASS / **PASS** / OOM | `3/18` (`16.7%`) | `3/12` (`25.0%`) | `0/6` | **`2/3`** | `0/3` | `1/6` |
| `purge_m64_a01_zslora` (`a05` alias) | `64` | `26.48` | `-46.3%` | `0.000000` PASS | PASS (`0.0463`) | PASS / **PASS** / OOM | `2/18` (`11.1%`) | `2/12` (`16.7%`) | `0/6` | **`2/3`** | `0/3` | `0/6` |
| `reap_m64_zslora` | `64` | `26.65` | `-45.9%` | `0.000000` PASS | PASS (`0.0404`) | PASS / **PASS** / OOM | `1/18` (`5.6%`) | `1/12` (`8.3%`) | `0/6` | `0/3` | `0/3` | `1/6` |
| `purge_m48_a01_zslora` (`a05` alias) | `48` | `20.95` | `-57.5%` | `0.000000` PASS | **PASS (`0.0372`)** | PASS / **PASS** / OOM | `0/18` (`0.0%`) | `0/12` (`0.0%`) | `0/6` | `0/3` | `0/3` | `0/6` |
| `reap_m48_zslora` | `48` | `20.95` | `-57.5%` | `0.000000` PASS | **FAIL (`0.0668`)** | PASS / **PASS** / OOM | `0/18` (`0.0%`) | `0/12` (`0.0%`) | `0/6` | `0/3` | `0/3` | `0/6` |
| `purge_m32_a01_zslora` (`a05` alias) | `32` | `15.25` | `-69.0%` | `0.000000` PASS | FAIL (`0.0967`) | PASS / **PASS** / OOM | `0/18` (`0.0%`) | `0/12` (`0.0%`) | `0/6` | `0/3` | `0/3` | `0/6` |
| `reap_m32_zslora` | `32` | `15.25` | `-69.0%` | `0.000000` PASS | FAIL (`0.0648`) | PASS / **PASS** / OOM | `0/18` (`0.0%`) | `0/12` (`0.0%`) | `0/6` | `0/3` | `0/3` | `0/6` |
| **`healed_purge_m64_a01` (Phase 2)** | **`64`** | **`26.48`** | **`-46.3%`** | **`0.000000` PASS** | **FAIL (`0.0603` pre; §4.1)** | Same `M = 64` base | **`5/18` (`27.8%`)** | **`5/12` (`41.7%`)** | `0/6` | `1/3` | **`1/3`** | **`3/6`** |

#### Key Hardware & Diagnostic Takeaways from Phase 1
- **Exact Physical Slicing Works Without Retraining Overhead:** Slicing `gate.weight`, `gate.e_score_correction_bias`, `experts.gate_up_proj`, and `experts.down_proj` across all `24` MoE layers yielded **`0.000000` maximum absolute logit difference** and `1.0000` exact argmax agreement against a masked full `128`-expert forward pass on every sliced arm.
- **Immediate `24K` LoRA-Attached Context Unlock on One `96 GB` GPU:** Under our PEFT LoRA-attached Phase 1 harness (`unpruned_m128_lora`), `16K` prefill consumed `86.15 GiB` (`1,700.4 tok/s`) and `24K` failed with `CUDA out of memory` (attempting `18.32 GiB` with `7.99 GiB` free; contrasting with raw base `69.77 GiB` without LoRA overhead in [EFM-TR-21](./21-breaking-4k-wall-disjoint-16k-eval-gate4-rejections.md)). Slicing to `M = 64` dropped `16K` prefill to **`63.35 GiB`** (`1,718.6 tok/s`, `-22.80 GiB`) and unlocked **`24K` cleanly** (`81.70 GiB` prefill at `1,534.4 tok/s`, `51.59 GiB` decode peak). Further slicing dropped `24K` prefill to `76.00 GiB` (`M = 48`) and `70.30 GiB` (`M = 32`). At `64K`, upstream Transformers' `32.00 GiB` `int64` `relative_distance` tensor still triggers OOM regardless of expert count.
- **Serving-Parity Separation at `M = 48`:** At `62.5%` sparsity (`20.95 GiB`, consumer `24 GB` GPU tier), **`PURGE M = 48` passed `EFM-TR-04` serving parity (`0.0372 ≤ 0.05`) while `REAP M = 48` failed (`0.0668 > 0.05`)**, showing that joint quadratic reconstruction better preserves tiled-vs.-eager numerical stability before extreme collapse sets in at `M = 32`.
- **Root Cause of Zero-Shot Multi-Turn Collapse (`records 6/6 → 0/6`):** Unlike a standard feedforward transformer, `Inkling-2-Mini-Base` loops its `12` core layers **`3×` per token** (`core_start = 6, core_end = 18, num_passes = 3`). Removing half of a `128`-expert pool compounds router-redistribution residuals three times per forward pass across every generated token. Raw Phase 1 trace forensics on `purge_m64_a01_zslora` confirmed the exact failure mechanism: all `6 / 6` `records` tasks executed Turns 1–2 (`list_files → read_file`) coherently, **`0 / 6` reached `run_python`**, and by Turn 3 the trajectory degraded into `repetition_loop` (`4 / 6`) or `truncated_tool_call` (`2 / 6`). By contrast, single-turn `formal_math` actually ticked **up** from `1 / 3` (unpruned) to **`2 / 3`** under both `PURGE M = 64` variants (`0 / 3` under REAP).

---

## 4. Phase 2: Post-Slice RLVR Healing on Physically Sliced `PURGE M = 64` (`26.48 GiB`)

Because Phase 1 falsified naive "prune and ship" on multi-turn looped RLVR while proving exact `0.000000` physical slicing and `-46.3%` VRAM savings, we tested whether a short, sovereign **post-slice healing pass** directly on the physically sliced `26.48 GiB` `PURGE M = 64` model could recover agentic competence without touching the reigning unpruned adapter on disk (`5,692.17 s` wall clock, exporting an isolated healed LoRA adapter; `context_bench` was not re-run since the `M = 64` base weight geometry is identical to Phase 1).

### 4.1 Healing Recipe & Telemetry

1. **Stage 2A — Clean-Room Oracle SFT (`16` steps, `start_index = 5100`, `59.1 s`):** Synthesized `16 / 16` Rust-verified clean-room trajectories (`0` closed teachers), `0` NaNs; assistant-only masked cross-entropy loss dropped smoothly from **`0.32622 → 0.26642`**.
2. **Stage 2B — Strict-Binary Deficit Round-Robin `Dr. GRPO` (`24` steps, `group_size = 4`, `start_index = 5200`, `kl_coef = 0.0`):** `0` NaNs across `96` live rollouts (`records 0 / 52`, `cyber_proto 4 / 40`, `formal_math 1 / 4`), yielding `1` mixed-variance active policy step (`formal_math 1 / 4`, `grad_norm = 1.5034`), `1` all-pass `4 / 4` group (`cyber_iam_delegation_safety`), and `22` all-fail zero-variance skips. Diagnostic KL averaged **`mean kl_k3 = 0.02207`** (`max kl_k3 = 0.07380`, exceeding `0.05` on `2 / 24` steps: Step 5 `0.06222` and Step 13 `0.07380`).
3. **Numerical Parity Transparency (`EFM-TR-04` FAIL on Phase 2 Probe):** On the Phase 2 pre-heal parity probe, `PURGE M = 64` recorded `efm_tr04_pre_heal.ws1_passed = false` (`ws1_mean_abs_logp_diff = 0.06029 > 0.05`, vs. `0.04632` on Phase 1's probe), with LoRA max-abs logit divergence `25.5167` pre-heal and `25.4872` post-heal (`efm_tr04_post_heal.passed = false`)—reinforcing that a `50%`-pruned `3×`-looped `128`-expert core sits right on the edge of tiled-vs.-eager BF16 numerical stability.

### 4.2 Stage 2C Paired Held-Out Results (`n = 18`, Exact Two-Sided McNemar)

| Paired Comparison (`healed_purge_m64_a01` vs. Reference) | Healed `M = 64` (`26.48 GiB`) | Reference | Delta (`pp`) | Retention / Lift | Contingency (`both / cand / ref / fail`) | Exact Two-Sided McNemar `p` |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **vs. `unpruned_m128_lora` (`49.27 GiB`, Overall `n = 18`)** | **`5 / 18` (`27.78%`)** `[12.50%, 50.87%]` | `8 / 18` (`44.44%`) `[24.56%, 66.28%]` | `-16.67 pp` | `0.625×` | `2 / 3 / 6 / 7` | `0.5078` |
| **vs. `unpruned_m128_lora` (Single-Turn Proof Subset `n = 12`)** | **`5 / 12` (`41.67%`)** | `2 / 12` (`16.67%`) | **`+25.00 pp`** | **`2.50×`** | **`2 / 3 / 0 / 7`** | `0.2500` |
| **vs. Pre-Heal `purge_m64_a01_zslora` (`n = 18`)** | **`5 / 18` (`27.78%`)** | `2 / 18` (`11.11%`) `[3.10%, 32.80%]` | `+16.67 pp` | **`2.50×`** | `1 / 4 / 1 / 12` | `0.3750` |
| **vs. `purge_m64_a05_loracal` (`n = 18`)** | **`5 / 18` (`27.78%`)** | `3 / 18` (`16.67%`) `[5.84%, 39.22%]` | `+11.11 pp` | `1.67×` | `2 / 3 / 1 / 12` | `0.6250` |
| **vs. `reap_m64_zslora` (`n = 18`)** | **`5 / 18` (`27.78%`)** | `1 / 18` (`5.56%`) `[0.99%, 25.76%]` | `+22.22 pp` | **`5.00×`** | `1 / 4 / 0 / 13` | `0.1250` |

Three concrete findings stand out from Phase 2:

1. **Half-VRAM Healed Model Surpassed Unhealed Unpruned `M = 128` on Single-Turn Proofs:** On the `12`-task single-turn subset (`formal_math`, `prove_or_disprove`, `cyber_proto`), `healed_purge_m64_a01` solved **`5 / 12` (`41.67%`)**—winning **`3` tasks unpruned missed and losing `0` tasks unpruned passed** (`both = 2, cand_only = 3, ref_only = 0`). Domain-by-domain: **`cyber_proto 3 / 6` (`50.0%`**, including `2 / 2` `cyber_iam_delegation_safety` and `1 / 2` `cyber_rate_limiter_dos`), **`formal_math 1 / 3` (`33.3%`)**, and **`prove_or_disprove 1 / 3` (`33.3%`)**—the **first arm in the entire `12`-arm campaign to solve `prove_or_disprove`**.
2. **Partial Multi-Turn Tool Recovery on `records`:** Pre-heal `purge_m64_a01_zslora` called `run_python` on `0 / 6` tasks. After just `16` SFT steps (`8` `records` examples) and `0` active `records` GRPO gradient updates, `healed_purge_m64_a01` recovered **`run_python` execution on `4 / 6` tasks** (`list_files → read_file → run_python`), stalling at `max_turns = 6` before finalizing (`0 / 6` pass). That demonstrates the multi-turn tool circuit is *recoverable* via post-slice SFT, not permanently destroyed, though `8` SFT trajectories were too few to cross the `records` RLVR zero-gradient threshold (`0 / 52` Stage 2B passes).
3. **Disciplined Gate 4 Decision:** Because overall accuracy (`5 / 18`) still trailed unpruned `M = 128` (`8 / 18`) on multi-turn `records`, Phase 2's `EFM-TR-04` probe failed (`0.0603 > 0.05`), and `max kl_k3` reached `0.0738 > 0.05` on `2 / 24` steps, **Gate 4 rejected promoting PURGE to default on looped `Inkling-2-Mini-Base`** (`enable_purge_pruning = false`, status `ADOPTED_OPT_IN`), leaving our reigning unpruned production adapters completely untouched (`0.00 pp` forgetting).

---

## 5. Architectural Diagnosis & CPU-Only `594B` `Inkling-2-Small` Blueprint

Why did `arXiv:2612.50731v1` report `89.2%` zero-retrain AIME 2026 retention at `75%` sparsity on `Inkling-2-Small`, whereas `50%` zero-retrain pruning broke multi-turn `records` on `Inkling-2-Mini-Base`? Inspecting `thinkingmachines/Inkling-2-Small/config.json` directly reveals two structural differences:

| Architectural Axis | `Inkling-2-Mini-Base` (`28B`) | `Inkling-2-Small` (`594B`) | Effect Under Extreme MoE Pruning |
| :--- | :---: | :---: | :--- |
| **Layer Structure** | `24` layers (**`12` core layers looped `3×`**) | **`48` distinct non-looped layers** | **Zero `3×`-loop residual compounding** per token on `Small` |
| **Routed Experts per Layer (`E`)** | `128` (`K = 8`, `n_shared = 0`) | **`384` (`K = 8`, `n_shared = 0`)** | **`3×` wider redundancy reservoir** per layer (`75%` pruned still keeps `96` experts!) |
| **MoE Parameter Share** | `24.47B` (`87.1%` of `28.1B`) | **`587.07B` (`99.1%` of `592.18B` text)** | Pruning removes almost pure weight footprint while preserving `5.11B` dense backbone |
| **Native Serving Precision** | `BF16` (`49.27 GiB` loaded) | **Native `modelopt` `NVFP4` (`317.1 GiB`)** | Compresses `594B` down to single-GPU `96 GB` Blackwell runtime |

### 5.1 Exact Verified `Inkling-2-Small` Footprint Projections (`592.2B` Text / `~594B` Total)

All figures below are computed directly from `thinkingmachines/Inkling-2-Small/config.json` (`48` layers, `H = 4608`, `I = 2304`, `E = 384`, `K = 8`, `5.11B` non-MoE text backbone `≈ 9.52 GiB` / `10.22 GB` BF16; using binary `GiB = 2^30` bytes with `BF16 = 2.00 B/param`, `FP8 + scales ≈ 1.01 B/param`, and `native NVFP4 = 0.5625 B/param` for MoE tensors):

| Target Kept Experts `M` | Pruning Ratio | Text Params (`B`) | BF16 Weights (`GiB`) | FP8-MoE + BF16 Dense (`GiB`) | Native `NVFP4`-MoE + BF16 Dense (`GiB`) | Est. Runtime w/ Vision + KV (`GiB`) | Target Deployment Hardware |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| `384` (Unpruned) | `0.0%` | `592.2B` | `1,103.0` | `561.7` | `317.1` | `~335` | `4× 96 GB` / `8× 80 GB` |
| `192` | `50.0%` | `298.6B` | `556.3` | `285.6` | `163.3` | `~176` | `1× B200 (180 GB)` / `2× 96 GB` |
| `96` (Paper Sweet Spot) | `75.0%` | `151.9B` | `282.9` | `147.6` | `86.4` | `~95` | `1× B200` / tight `1× 96 GB` |
| **`64` (Recommended 1-GPU RLVR)** | **`83.3%`** | **`103.0B`** | `191.8` | `101.6` | **`60.8`** | **`~70.8`** | **`1× 96 GB` Blackwell (`~25 GiB` free for LoRA + KV)** |
| **`48` (High-Headroom 1-GPU RLVR)** | **`87.5%`** | **`78.5B`** | `146.2` | **`78.5`** | **`48.0`** | **`~56.2`** | **`1× 96 GB` Blackwell (`~40 GiB` free in NVFP4; or FP8!)** |

### 5.2 One-Time Streaming Calibration Economics (Zero Backprop)

Because PURGE's quadratic surrogate operates **independently per MoE layer** (`384 × 384` FP64 matrix = only `1.125 MiB` / `1.18 MB` per layer), calibrating `Inkling-2-Small` requires **zero multi-layer backpropagation**:

1. Load `Inkling-2-Small` (`317.1 GiB` native `NVFP4`) once across a single `8×` GPU node and stream `~128` disjoint clean-room reasoning trajectories (`~64K` tokens, using multi-token decoded span matching for `</think>` / `<tool_call>` boundary weights) in **one forward pass** (`~25–35 min` GPU time).
2. Solve Stage 1 FISTA QP (`384` variables, `< 1 s / layer`) and Stage 2 exact `O(1)` Gram-update swaps (`~15 s / layer` across `48` CPU cores -> `< 3 min` total) **simultaneously for `M ∈ {96, 64, 48}`** from the same calibration bank.
3. Physically slice router weights, `e_score_correction_bias`, expert projections, and per-expert `NVFP4` scale tensors on CPU/NVMe, verify `0.000000` masked-vs.-sliced drift on a 1-batch check, save all three standalone checkpoints, and tear down the `8×` GPU node immediately.

| Transient `8×` Node Option | Total VRAM | Est. End-to-End Wall Clock (Download + 1 Pass + Slice + Verify + Export) | Market Hourly Range | Estimated One-Time Cost (Emits `M = 96`, `M = 64`, `M = 48`) |
| :--- | :---: | :---: | :---: | :---: |
| **`8× H100 80 GB` (SXM5)** | `640 GB` | `~1.5 – 2.5 h` | `$16 – $24 / h` | **`~$24 – $60`** |
| **`8× H200 141 GB` (SXM)** | `1,128 GB` | `~1.2 – 2.0 h` | `$24 – $34 / h` | **`~$29 – $68`** |
| **`8× B200 180 GB` (Native NVFP4)** | `1,440 GB` | `~0.8 – 1.5 h` | `$36 – $52 / h` | **`~$29 – $78`** |

A single `~$24–$78` calibration burst permanently turns a `594B` multi-node MoE into `M = 64` (`~70.8 GiB` runtime) and `M = 48` (`~56.2 GiB` runtime) standalone checkpoints that run sovereign post-slice RLVR forever on **one `96 GB` Blackwell GPU** at `$0.00` per-rollout judge API cost.

---

## 6. Limitations & Practical Rules for Independent Labs

1. **Small Held-Out Sample Size (`n = 18`) & Healing Attribution:** Because each arm executed full multi-turn container/compiler rollouts across the `12`-arm matrix (`180` unique / `234` matrix rollouts total), paired McNemar `p`-values (`p = 0.25` on the `n = 12` single-turn proof jump, `p = 0.125` vs. REAP) are directional engineering signals rather than `p < 0.01` asymptotic proofs. Moreover, the `+25.00 pp` single-turn lift (`5 / 12` vs. `2 / 12`) reflects the combined effect of **pruning plus `16` SFT + `24` GRPO healing steps** (no equal-budget unpruned healing control was run); larger held-out validation is required before promoting any pruned checkpoint to production.
2. **Looped vs. Non-Looped Pruning Law:** Never extrapolate non-looped `384`-expert static-math pruning retention (`Inkling-2-Small`) blindly onto `3×`-looped `128`-expert multi-turn agents (`Inkling-2-Mini-Base`). Always test multi-turn tool-calling suites alongside single-turn proofs.
3. **Post-Slice Healing Is Mandatory for Agentic Deployment:** Treat extreme MoE pruning as a **two-step workflow**—(i) exact zero-drift physical slicing with LoRA-attached calibration and decoded multi-token boundary matching, followed by (ii) clean-room post-slice RLVR healing sized to keep multi-turn domains above the zero-gradient threshold (`> 16` clean-room trajectories per multi-turn domain).

---

*English for Machines — Be the tide. Raise all intelligence.*
