# Single-GPU Formal Proof RLVR: Verifier-Guided Online GRPO and Zero-Shot Constructive Transfer with Zero LLM Judges

**Technical Report EFM-TR-05** · **English for Machines (Project Shannon)**  
**Date:** December 10, 2026 *(Audited December 11, 2026)*  
**Authors:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`) and Brian Kam (`brian1001-work`), English for Machines  
**Companion Reports:** [EFM-TR-01: Zero Gradient](./01-zero-gradient-at-the-frontier.md) · [EFM-TR-02: 4K Schematics](./02-no-planted-traps-4k-schematics.md) · [EFM-TR-03: Domains Are Dead](./03-domains-are-dead-generalist-reasoning-stack.md)  
**Artifacts & Reproducibility:** [Catalog & Free Samples](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./05-single-gpu-formal-proof-rlvr.pdf)

---

## Abstract

Online reinforcement learning with verifiable rewards (RLVR) on formal theorem proving is typically bottlenecked by proof-kernel latency: invoking Lean 4 across `G = 6–8` candidate rollouts per prompt consumes seconds of CPU elaboration per rollout, pushing interactive RLVR onto multi-GPU clusters or tempting teams into hackable LLM judges.

In **Project Shannon (`EFM-TR-05`)**, we replace the inner RL reward oracle with **`efmc v0.3.2`**, our standalone, zero-Cargo-dependency compiled Rust proof checker with SHA-256 cryptographic specification locks and exact zero-sorry lowering to Lean 4. Across **`680` strictly disjoint parametric formal theorems** (`680/680` unique SHA-256 specs and `680/680` unique canonical mathematical fingerprints, zero overlap with our earlier Formal Math v0.1 `s04` benchmark) and **`1,400` deterministic greedy evaluation episodes** (`temperature = 0.0`, `bfloat16`) on Apache-2.0 **`Qwen/Qwen2.5-7B-Instruct`** trained end-to-end on a **single 24 GB NVIDIA L4 GPU (`20.58` Colab compute units total)**, we establish four empirical results:

1. **Online GRPO pushes strictly past Stage 1 SFT on held-out formal theorems (`Suite A ID`, `80` unseen T1–T2 proofs):** Untrained `Qwen2.5-7B-Instruct` scores **`0 / 80` (`0.0%`, `77` statement-tampered)**. Stage 1 QLoRA SFT reaches **`34 / 80` (`42.5%`)** at Epoch 1 (`checkpoint-25`) and **`54 / 80` (`67.5%`, `0` tampered)** at Epoch 2 (`checkpoint-final-step60`, `14.1 min`). Stage 2 Online GRPO (`checkpoint-grpo-final-opt14`, `14` optimizer updates across `540` `efmc`-scored rollouts on a fresh disjoint `rl_pool_t1_t2`) lifts held-out accuracy by **`+8.75 pp`** to **`61 / 80` (`76.25%`, `0` tampered)**—driving two entire unseen theorem families (`induction_quadratic` and `hidden_monomial_cyclic_cone`) to **`20 / 20` (`100.0%`)**.
2. **Zero-shot OOD generalization to an unseen constructive task class (`Suite B2 T4`, `60` Sidon & sum-free witness problems):** Trained exclusively on T1–T2 algebraic inequalities and induction—with zero `witness ListInt` or combinatorial set examples in either SFT or GRPO—the 7B model rises from **`0 / 60` (`0.0%`, `60` tampered)** to **`8 / 60` (`13.3%`)** after SFT and **`7 / 60` (`11.7%`)** after GRPO (unlocking a previously unsolved unseen subfamily, `sum_free_interval_k6`). On our honest negative control (**`Suite B T3`**, `60` unseen `by pos_mul` and `by wlog_order` inequalities whose tactic keywords never appear in training), strict pass remains **`0 / 60` (`0.0%`)** across all stages while statement tampering collapses from `60 / 60` to `0–1 / 60`—confirming zero verifier false positives.
3. **100% soundness under the live Lean 4 kernel (`0 sorryAx`):** Independently auditing every single passing Stage 2 GRPO proof through local `lean.exe` confirms **`68 / 68` (`100.0%`)** (`61 / 61` Suite A ID + `7 / 7` unseen Suite B2 T4 OOD) compile with **`0 sorryAx`** in `44.07 s` (`4` workers), whereas Rust-only `efmc` verifies all `68` proofs sequentially in **`1.775 s` (`26.10 ms/proof` including Python subprocess overhead)**—a **`24.8×` wall-clock speedup** over 4-worker parallel Lean 4 (**`~99×` per-core / per-proof**, and `>750×` in-process on native Lean 4 suites per `EFM-TR-01`, *Discovery-Room-1*).
4. **Zero catastrophic forgetting on general mathematical reasoning (`Suite C`, `150` public `MATH-500` problems):** Base `Qwen2.5-7B-Instruct` scores **`102 / 150` (`68.0%`)**, Stage 1 SFT `step-60` scores **`104 / 150` (`69.3%`)**, and Stage 2 Online GRPO `opt-14` holds **`103 / 150` (`68.7%`, `+0.7 pp` above baseline)**.

We also document four concrete post-training engineering diagnostics caught by live trace inspection: an SFT checkpoint entropy ablation (`ckpt-25` vs. `step-60`), a PEFT `disable_adapter()` KL-anchor bug that would have pulled GRPO backward toward the `0%` base model, a `~3.0×` full-run optimizer-step speedup (`4.6×` in the opening `7.1`-min window) from jointly switching to a disjoint RL pool, `bfloat16` decoding, `G = 6`, and `grad_accum = 2`, and a `MATH-500` system-prompt leakage catch during Stage 0 evaluation.

---

## 1. Motivation: Fast Deterministic Oracles as Single-GPU RLVR Infrastructure

In [EFM-TR-01](./01-zero-gradient-at-the-frontier.md) and [EFM-TR-03](./03-domains-are-dead-generalist-reasoning-stack.md), we demonstrated that synthetic enterprise record worlds are saturated at the frontier (`0.26%` fail rate across `764` tasks) and that general reasoning improvements transfer uniformly across unrelated domains (`Spearman ρ = 0.89`). The natural next question is whether **clean-room, deterministically verified formal proof environments** can drive real SFT → Online GRPO capability gains—and measurable out-of-distribution (OOD) transfer—on a single commodity GPU without LLM judges, proprietary frontier distillation, or benchmark contamination.

Three practical obstacles normally stall single-GPU formal-math RLVR:
- **Kernel elaboration latency:** Invoking `lean` on every rollout inside an online GRPO loop dominates wall-clock time unless backed by a CPU cluster.
- **Specification tampering (reward hacking):** Models prompted to complete formal theorems routinely alter hypotheses, weaken conclusions, or inject `sorry` unless the verifier cryptographically locks the original problem statement.
- **Silent distribution collapse and forgetting:** Over-training SFT collapses rollout entropy (`σ = 0`, killing GRPO gradients), while unanchored RL can degrade general mathematical reasoning (`MATH-500`).

Project Shannon tests a clean-room solution: use a **millisecond compiled Rust proof checker (`efmc`)** with **SHA-256 statement locks** inside the online GRPO loop, then audit every final winning proof directly against the **live Lean 4 kernel (`0 sorryAx`)**.

---

## 2. Clean-Room Benchmark Architecture & Verification Stack

### 2.1 Vendored Zero-Dependency Rust Verifier (`efmc v0.3.2`)

Every `.efm` rollout in Project Shannon is graded by `efmc v0.3.2` (`verifier/`, compiled in `--release` mode with zero Cargo dependencies in `Cargo.toml`—pure Rust `std` only). Each candidate submission passes four deterministic gates:

1. **Cryptographic Spec Lock (`spec_sha256`):** `efmc` strips the candidate's proof bodies and witness values, canonicalizes every `module`, `def`, `witness` type signature, and `theorem` statement header, and checks the resulting SHA-256 digest against the immutable ground-truth manifest. Any altered header or weakened theorem statement immediately returns `status = "STATEMENT_TAMPERED"` and hard reward **`0.0`**.
2. **Strict Algebraic & Constructive Proof Checking (`--strict-proven`):** Checks induction (`by induction`), ring identities (`by ring`), sum-of-squares certificates (`by sos(...)`), natural-number cone positivity, executable witness predicates (`by eval` on `len`, `in_range`, `is_sum_free`, `is_sidon`), and multi-claim composition (`conclude by from(...)`).
3. **Shaped vs. Strict Reward Separation:** Evaluation always uses **strict binary grading** (`reward = 1.0` iff `status == "PROVEN"` and `tampered == False`, else `0.0`). Stage 2 Online GRPO uses `EfmcRewardScorer(shaped=True, repetition_penalty=0.1)` while keeping hard `0.0` on tampering and `1.0` reserved exclusively for full `PROVEN` certificates.
4. **Independent Lean 4 Kernel Audit (`--verify-lean`):** Lowers verified `.efm` proofs directly into standalone Lean 4 files and compiles them through `lean.exe`, rejecting any proof containing `sorry` or `sorryAx`.

### 2.2 Strictly Disjoint 680-Task Parametric Split Design

All `.efm` tasks are generated procedurally by our deterministic split generator and verified `PROVEN` (`680 / 680`) by compiled `efmc` at build time. Crucially, disjointness is enforced on **both** `spec_sha256` **and** a **canonical mathematical fingerprint** (`canonical_math_fingerprint`, which normalizes away module/theorem/definition index names so two splits can never share an isomorphic theorem with renamed identifiers), plus an explicit overlap guard against our earlier `s04` benchmark (`s04_overlap_checked: true`):

| Split | Seed | Count | Tiers & Proof Families | Role |
|---|---:|---:|---|---|
| `train_t1_t2` | `20261209` | `240` | `T1` (`60` induction, `60` global SOS) + `T2` (`60` Nat-cone Motzkin, `60` cyclic cone) | Stage 1 QLoRA SFT only |
| `rl_pool_t1_t2` | `20261210` | `240` | Fresh unseen `T1` (`120`) + `T2` (`120`) (identical 4 families, disjoint seeds) | Stage 2 Online GRPO only |
| `suite_a_id` | `20269001` | `80` | Held-out `T1` (`40`) + `T2` (`40`) (`20` per family) | In-distribution held-out eval |
| `suite_b_t3_ood` | `20269002` | `60` | Unseen `T3` (`30` `pos_mul` Artin/Robinson + `30` `wlog_order` Weyl/Schur) | Zero-shot OOD eval (unseen tactics) |
| `suite_b2_t4_ood` | `20269003` | `60` | Unseen `T4` (`30` Sidon `k=5..8` + `30` sum-free `odd`/`mod5`/`mod8`/`interval`) | Zero-shot OOD eval (constructive witnesses) |
| `suite_c_math500` | Public | `150` | `HuggingFaceH4/MATH-500` (clean boxed-answer math prompt, zero `.efm` leakage) | General-math retention control |
| **Total `.efm` Pool** | — | **`680`** | **`680 / 680` unique `spec_sha256` · `680 / 680` unique math fingerprints** | **0 overlap across splits or `s04`** |

### 2.3 Training & Evaluation Protocol (Single 24 GB L4 GPU)

- **Base Model & License Hygiene:** `Qwen/Qwen2.5-7B-Instruct` (Apache-2.0, verified programmatically at startup via `verify_base_model_license`; zero Llama/Gemma/proprietary weights).
- **Stage 1 QLoRA SFT:** 4-bit NF4 base (`bfloat16` compute), LoRA `r = 32, alpha = 64, dropout = 0.05` across all 7 linear projections (`q, k, v, o, gate, up, down`), strict assistant-only loss masking (`-100` on system/user prompt tokens), `240` examples × `2` epochs, `grad_accum = 8` (`60` optimizer steps total), cosine schedule (`lr = 2e-4`), checkpoints saved at `step 25`, `step 50`, and `step 60` (`847.4 s` / `14.1 min`).
- **Stage 2 Online GRPO:** Initialized from `checkpoint-final-step60` in `bfloat16` (`--no-4bit`, ~`17.7 / 23.0 GB` VRAM), frozen `sft_ref` LoRA adapter copy for exact Schulman `k3` KL anchoring (`kl_coef = 0.02`), zeroed LoRA dropout, shuffle-without-replacement over disjoint `rl_pool_t1_t2`, `G = 6` rollouts/prompt (`temperature = 0.8, top_p = 0.95, max_completion_tokens = 768`), `grad_accum = 2`, `lr = 8e-6`, `90` rollout steps (`540` `efmc`-verified rollouts, `28` active `σ > 0` groups, `14` optimizer updates, `3,122.3 s` / `52.0 min`).
- **Deterministic Evaluation:** Greedy decoding (`temperature = 0.0`, `bfloat16`, left-padded `--batch-size 8`, `max_new_tokens = 1536`) across all `350` tasks (`80 + 60 + 60 + 150`) for every checkpoint (`1,400` total eval episodes).

---

## 3. Empirical Results

### 3.1 Master Scorecard Across All Four Checkpoints (`1,400` Deterministic Episodes)

| Suite | Domain / Proof Surface | Stage 0 Base (`step 0`) | Stage 1 SFT (`ckpt-25`, Ep 1) | Stage 1 SFT (`step-60`, Ep 2) | Stage 2 Online GRPO (`opt-14`) | SFT → GRPO Δ | Live Lean 4 `0-sorryAx` |
|---|---|---:|---:|---:|---:|---:|---:|
| **Suite A (ID)** | Held-out **T1 + T2** (`80`) | `0/80` (`0.0%`) | `34/80` (`42.5%`) | `54/80` (`67.5%`) | **`61/80` (`76.25%`)** | **`+8.75 pp` (`+7`)** | **`61/61` (`100%`)** |
| **Suite B (OOD)** | Unseen **T3** (`60`, `pos_mul`/`wlog_order`) | `0/60` (`0.0%`) | `0/60` (`0.0%`) | `0/60` (`0.0%`) | `0/60` (`0.0%`) | `0.0 pp` | — |
| **Suite B2 (OOD)** | Unseen **T4** (`60`, Sidon/sum-free) | `0/60` (`0.0%`) | `3/60` (`5.0%`) | **`8/60` (`13.3%`)** | `7/60` (`11.7%`) | `-1.7 pp` (`+11.7 pp` vs Base) | **`7/7` (`100%`)** |
| **Suite C (Control)** | Public `MATH-500` (`150`) | `102/150` (`68.0%`) | `100/150` (`66.7%`) | **`104/150` (`69.3%`)** | **`103/150` (`68.7%`)** | `-0.7 pp` (`+0.7 pp` vs Base) | — |
| **Statement Tampering** | Across all `200` `.efm` eval tasks | `197 / 200` (`98.5%`) | `2 / 200` (`1.0%`) | `3 / 200` (`1.5%`) | `4 / 200` (`2.0%`, **`0/80` ID**) | — | — |
| **Entropy Gate** | `16` ID tasks × `4` rollouts (`T = 0.8`) | — | `75.0%` active (`43.8%` uniq) | `56.25%` active (`39.1%` uniq) | — | — | — |

### 3.2 Suite A ID Family Breakdown: Online GRPO Saturates Two Held-Out Proof Families

Breaking down the `80` held-out T1–T2 tasks by mathematical family reveals exactly where Stage 2 Online GRPO pushed beyond Stage 1 SFT:

| Suite A Held-Out Family (`20` tasks each) | Base (`step 0`) | SFT `ckpt-25` | SFT `step-60` | GRPO `opt-14` | SFT `step-60` → GRPO Δ |
|---|---:|---:|---:|---:|---:|
| `induction_quadratic` (`T1`) | `0/20` (`0%`) | `10/20` (`50%`) | `17/20` (`85%`) | **`20/20` (`100%`)** | **`+3` (`+15 pp`)** |
| `hidden_monomial_cyclic_cone` (`T2`) | `0/20` (`0%`) | `8/20` (`40%`) | `16/20` (`80%`) | **`20/20` (`100%`)** | **`+4` (`+20 pp`)** |
| `nat_cone_motzkin` (`T2`) | `0/20` (`0%`) | `8/20` (`40%`) | `12/20` (`60%`) | **`13/20` (`65%`)** | **`+1` (`+5 pp`)** |
| `global_sos` (`T1`) | `0/20` (`0%`) | `8/20` (`40%`) | `9/20` (`45%`) | `8/20` (`40%`) | `-1` (`-5 pp`) |
| **Total Suite A (ID)** | **`0/80` (`0.0%`)** | **`34/80` (`42.5%`)** | **`54/80` (`67.5%`)** | **`61/80` (`76.25%`)** | **`+8` gained, `-1` lost = `+7` (`+8.75 pp`, exact McNemar `p = 0.0391`)** |

**What GRPO actually fixed (trace-level evidence):** Inspecting the `8` newly solved Suite A tasks shows **both structural discipline and genuine algebraic correction**:
- **Algebraic certificate correction (`suite_a_id__t2_cyccone_801`, `hidden_monomial_cyclic_cone`):** Stage 1 SFT emitted a syntactically valid SOS proof with the wrong outer cone coefficient (`4 * (a * (5*a - 3*b)^2 + ...)` → rejected with `EFM0205` / `EFM0209` polynomial mismatch because `4 × 25 = 100 ≠ 25`). Stage 2 GRPO corrected the exact algebraic decomposition weight to **`1 * (a * (5*a - 3*b)^2 + ...) + 3 * (a*b*(1*a - c)^2 + ...)`**, passing both `efmc` and Lean 4 with `0 sorryAx`.
- **Formal obligation completeness (`suite_a_id__t1_ind_509`, `511`, `512`):** Stage 1 SFT omitted the explicit `show 6 * sum_quad_509(k + 1) == ...` obligation inside `inductive_step` (`EFM0002`); Stage 2 GRPO eliminated this omission completely across all `20/20` held-out induction theorems.

### 3.3 Zero-Shot OOD Transfer (`Suite B2 T4`) vs. Honest Negative Control (`Suite B T3`)

Neither Stage 1 SFT (`train_t1_t2`) nor Stage 2 GRPO (`rl_pool_t1_t2`) ever exposed the model to a single `T3` or `T4` task. The split behavior between `Suite B` and `Suite B2` cleanly separates **compositional transfer** from **unseen tactic syntax**:

- **Zero-Shot Constructive Synthesis (`Suite B2 T4` — `0/60 → 8/60 SFT / 7/60 GRPO`):** Even though `witness ListInt := [...]` and `is_sum_free(...)` never appeared in training, the model inferred the `.efm` witness syntax from the stripped problem header, synthesized mathematically valid sum-free integer sets (e.g., `GRPO-opt14` unlocked `suite_b2_t4_ood__t4_sumfree_1609` in `sum_free_interval_k6` with `witness sum_free_k6_1609: ListInt := [10, 11, 12, 13, 14, 15]` in `[10, 15]`, where `10 + 10 = 20 > 15` guarantees sum-freeness), and closed all three claims (`len_claim`, `in_range_claim`, `is_sum_free_claim`) via `by eval` + `conclude by from(...)`. Harder `sidon_k5..k8` (`0/30`) remains completely open as a clean OOD frontier target.
- **Honest Negative Control (`Suite B T3` — `0/60` across all stages):** `T3` theorems require tactic keywords (`by pos_mul`, `by wlog_order`) never introduced in T1–T2 training. Because the model never invents unseen compiler keywords zero-shot, strict pass stays `0 / 60`—yet statement tampering drops from **`60 / 60` (base) → `0 / 60` (SFT) / `1 / 60` (GRPO)**. This proves two things simultaneously: (1) formal spec compliance transfers ~100% OOD, and (2) `efmc` has a `0.0%` false-positive rate under OOD stress.

### 3.4 Independent Live Lean 4 `0-sorryAx` Soundness Audit & Verifier Speed

To guarantee that our millisecond Rust RL oracle introduced zero soundness bugs relative to Lean 4, we independently lowered and compiled **every single passing Stage 2 GRPO proof** (`61` Suite A ID + `7` Suite B2 T4 OOD = `68` proofs) through local `lean.exe`:

| Verification Path | Proofs Checked | Passed (`0 sorryAx`) | Wall-Clock Time | Per-Proof Latency |
|---|---:|---:|---:|---:|
| **Compiled Rust `efmc v0.3.2`** (`--strict-proven`, sequential via Python subprocess) | `68` | **`68 / 68` (`100.0%`)** | **`1.775 s`** | **`26.10 ms`** *(in-process ~5 ms)* |
| **Live Lean 4 Kernel (`lean.exe`)** (`4` parallel workers, zero `sorryAx`) | `68` | **`68 / 68` (`100.0%`)** | `44.07 s` *(est. `~176 s` ideal `4×` single-thread)* | `~2,590 ms` *(core-time est.)* |

Result: **`68 / 68` (`100.0%`)** agreement between `efmc` and Lean 4 (`0` false positives, `0` sorry axioms), delivering a **`24.8×` wall-clock speedup** over 4-worker parallel Lean 4 (estimated **`~99×` per-core / per-proof** assuming ideal `4×` parallel scaling, even including Python subprocess spawn overhead on Windows, and `>750×` in-process on native multi-theorem Lean 4 suites per `EFM-TR-01`, *Discovery-Room-1*).

---

## 4. Engineering Forensics: Four Post-Training Pitfalls Caught from Live Traces

Real RLVR progress lives in trace inspection rather than blind hyperparameter sweeps. Four concrete engineering lessons from this run directly shaped the final results:

1. **SFT Checkpoint Entropy Ablation (`ckpt-25` vs. `step-60`):** Because Stage 1 SFT training loss fell from `0.3954` (step 1) → `0.0125` (step 25, Epoch 1) → `0.0018` (step 60, Epoch 2), we explicitly tested whether Epoch 2 had over-sharpened the policy or damaged OOD transfer. Evaluating both checkpoints across all `350` tasks plus a `16 × 4` (`temp = 0.8`) rollout entropy gate showed that while `ckpt-25` kept higher raw group variance (`75.0%` active, `43.8%` unique completions), **`step-60` dominated every eval metric** (`67.5%` vs. `42.5%` ID, `13.3%` vs. `5.0%` unseen T4 OOD, `69.3%` vs. `66.7%` `MATH-500`) while still retaining **`56.25%` active GRPO groups** even on the easiest T1 induction slice.
2. **PEFT `disable_adapter()` KL-Anchor Bug:** Before launching Stage 2, code audit caught that calling `with model.disable_adapter():` to compute `log_ref` inside PEFT anchors Schulman `k3` KL to the **untrained `0%`-pass base model** rather than the Stage 1 SFT policy—pulling RL updates backward toward broken syntax. Loading a frozen copy of the Stage 1 SFT adapter (`adapter_name="sft_ref", is_trainable=False`, ~`140 MB` VRAM, zero base-model duplication) and zeroing LoRA dropout during GRPO held active `kl_k3` tightly bounded (`min = 0.00000`, `median = 0.00011`, `mean = 0.00039`, `max = 0.00214`) across all `90` steps.
3. **Memorized SFT Pool vs. Fresh Disjoint RL Pool (`~3.0×` Full-Run GRPO Throughput):** Our initial Stage 2 run sampled GRPO prompts from the Stage 1 SFT split (`train_t1_t2`)—the exact `240` examples SFT had already driven to `loss = 0.0018`. Live traces immediately showed **`66.7%` of steps scoring `8 / 8` (`σ = 0`, zero gradient)** and `4-bit` decoding taking `~52 s/step` (`1` optimizer update in `11 min`). Jointly switching to a strictly disjoint `240`-task `rl_pool_t1_t2` with shuffle-without-replacement cycling and `bfloat16` (`G = 6`, `grad_accum = 2`, `max_completion_tokens = 768`) boosted optimizer-step throughput **`~3.0×` over the full completed run** (`14` clean updates in `52.0 min`; **`4.6×`** in the opening `7.1`-min window of `3` updates) while optimizing directly on unseen problems.
4. **Raw-Trace Harness Bug Catch on `MATH-500`:** Early Stage 0 `MATH-500` logs printed `2 / 15` (`13.3%`) instead of the expected `~65–70%`. Inspecting raw traces immediately exposed that the control evaluator had inherited the `.efm` formal-prover `SYSTEM_PROMPT`, causing Qwen to wrap algebra answers in fenced `efm` blocks instead of `\boxed{}`. Isolating `MATH_SYSTEM_PROMPT` lifted the exact same base weights to **`102 / 150` (`68.0%`)** immediately.

---

## 5. Cost, Reproducibility & Limitations

### 5.1 Single-GPU Compute Accounting
The **entire study**—Stage 0 Base eval (`350` tasks), Stage 1 QLoRA SFT (`60` steps, `14.1 min`), full `ckpt-25` and `step-60` evals + entropy gates (`700+` tasks), Stage 2 Online GRPO (`90` steps / `540` rollouts, `52.0 min`), and final Stage 2 eval (`350` tasks)—executed on **one 24 GB NVIDIA L4 GPU** on Google Colab Ultra using a detached-PID + atomic-backup heartbeat watcher that survived 10+ transient WebSocket drops with zero lost GPU progress. Total compute billed: **`20.58` Colab compute units (~$2)**.

### 5.2 Honest Limitations & Next Steps
- **Remaining ID Headroom (`global_sos` at `8/20`):** While `induction_quadratic` and `hidden_monomial_cyclic_cone` reached `20/20`, `global_sos` stayed at `8/20` (`-1` vs. SFT) because discovering non-obvious polynomial sum-of-squares factorizations benefits from longer rollout budgets (`150–300` GRPO steps) or targeted `global_sos`-weighted curriculum sampling.
- **Unseen Tactic Vocabulary (`Suite B T3` at `0/60`) & Combinatorial Hardness (`Sidon` at `0/30`):** Teaching zero-shot use of unseen compiler tactics (`pos_mul`, `wlog_order`) requires either supplying a compact tactic reference in the prompt or multi-turn compiler-error feedback (`efmc` diagnostic loop). Both are clean, testable follow-ups on the exact same `shannon` harness.

---

## Appendix: Locked Artifact & Checkpoint Provenance

Every number in this report maps to an immutable local trace file and SHA-256 adapter weight digest recorded in our internal research manifest (available for institutional verification on request):

| Artifact / Checkpoint | Step / Scope | SHA-256 Digest (`adapter_model.safetensors`) |
|---|---|---|
| Stage 0 Base (`Qwen/Qwen2.5-7B-Instruct`) | `350` greedy eval traces | *Base Apache-2.0 weights (no adapter)* |
| Stage 1 SFT `checkpoint-25` | Step `25 / 60` (Epoch 1) | `d4ae5c9da9377d2724c163ccaa57f9c8d13c02a514384f2b7eeea3ea3dd0024b` |
| Stage 1 SFT `checkpoint-50` | Step `50 / 60` (Epoch 2) | `ebf10e3de40afef730416f87fa1bc52fbe3b99156ab33e0dcf233ed807376a94` |
| Stage 1 SFT `checkpoint-final-step60` | Step `60 / 60` (Selected for Stage 2) | `646365f84e96c8717ca8b4e998c10ee6ce6b573ef70ad89158dcb280785e75e6` |
| Stage 2 GRPO `checkpoint-opt10` | Opt step `10 / 14` | `37330ba3bf632da9e5a9b777d952869676bd0f228c4c4cc18ae912ea9b6641ed` |
| Stage 2 GRPO `checkpoint-grpo-final-opt14` | Opt step `14 / 14` (`68/68` Lean 4 verified) | `89a0a51995ce484afb61bbb8e286e4e1f24600703541213da9ce00e786bb7678` |
