# Low-KL Procedural RLVR on Raw Base Weights: Locally Linear Weight Breeding, Zero-RLHF Executive Control, Sycophancy Recovery, and Reversible Rollback

**Technical Report EFM-TR-09** · **English for Machines (Julie Sovereign RLVR Lineage)**  
**Date:** December 26, 2026  
**Author:** Michael Spletstoser (`ICodeService4u`), English for Machines  
**Companion Reports:** [EFM-TR-01](./01-zero-gradient-at-the-frontier.md) · [EFM-TR-02](./02-no-planted-traps-4k-schematics.md) · [EFM-TR-03](./03-domains-are-dead-generalist-reasoning-stack.md) · [EFM-TR-04](./04-project-laura-vision-tower-lora-disentanglement.md) · [EFM-TR-05](./05-single-gpu-formal-proof-rlvr.md) · [EFM-TR-06 (PDF)](./06-procedural-grading-study.pdf) · [EFM-TR-07](./07-per-fold-delta-lora-looped-transformers.md) · [EFM-TR-08](./08-programmatic-tool-calling-4k-context-cliff.md)  
**Artifacts & Reproducibility:** [Storefront & Open Benchmarks](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.pdf)

---

## Abstract

In mainstream AI post-training, "synthetic data" usually means generating supervised transcripts with a frontier LLM for a smaller student model to imitate. Off-policy distillation drives heavy KL divergence from pretraining weights, imposes an alignment/lobotomy tax, inherits teacher sycophancy, and fractures weight space into incompatible loss valleys where merging specialist checkpoints degrades accuracy.

We document the opposite regime across `22` single-GPU RLVR rounds on **Julie**, our sovereign open-weight model post-trained directly on raw **`thinkingmachines/Inkling-2-Mini-Base`** (a 128-expert top-8 MoE 3-loop transformer) using **100% clean-room procedural synthesis** (zero external LLM API calls, zero closed-model teacher distillation) and compiled **Rust and Lean 4.37.1 verifiers** (`0` LLM judges, `$0.00` per-rollout judge API cost). Keeping policy updates strictly on-policy at microscopic KL divergence (**`kl_k3 = 0.002` to `0.0067`**) unlocks five empirically verified properties:

1. **Per-Fold Delta Phase Transition (`r19`):** Replicating `EFM-TR-07`'s "Training Wheels OFF" effect `3/3` times on early checkpoints (`TR-07`: `46.88% → 54.17%`; `r13`: `47.92% → 51.04%`; `r18`: `43.75% → 52.08%`), we observe the exact **sign flip** in `Julie-r19` once mean per-fold delta `L2` norm reaches `0.0351` (`13×` `TR-07`): turning fold deltas OFF drops holdout accuracy from **`50.00%` (`48/96`) down to `44.79%` (`43/96`, `-5.21 pp`)**, proving per-fold deltas graduate from training scaffolds into load-bearing organs.
2. **Locally Linear Weight Breeding (`+9.37 pp` with Zero Extra Training):** Inside a tight low-KL basin (`kl_k3 < 0.016`) anchored to the same frozen base, plain `50/50` linear averaging of two single-GPU specialists (`Julie-r12-v2` `51/96` + `Julie-r18` `50/96` ZD) jumps **`+9.37 pp`** over our prior all-time record to **`61 / 96` (`63.54%`, 95% Wilson CI `[53.57%, 72.48%]`, exact paired McNemar `p = 0.0117`)**, sweeping `records` **`40 / 40` (`100.0%`)**, passing `21 / 21` Lean 4.37.1 axiom audits (`0 sorryAx`), and beating `TIES` merging (**`53 / 96`**, `-8.33 pp`) with zero extra gradient steps.
3. **Zero-RLHF Executive Control vs. Raw Base Soup (`23.68 MB` LoRA):** On `"Merry Christmas!"`, raw `Inkling-2-Mini-Base` stalls `105.8 s` dumping pretraining JSON soup. With the `23.68 MB` pure-RLVR adapter active (`0` chat SFT, `0` RLHF, `0` human preference labels, `0` vision training), Julie holds clean chat, refuses to invent benchmark scores, spontaneously authors a working animated HTML/CSS/JS Christmas card, and compiles a first-try zero-shot 2-variable Sum-of-Squares proof (`2/2` obligations proven in Rust `efmc`).
4. **Interactive Red-Teaming & Epistemic Spine (`Deleting the Number 2`):** Live red-teaming exposed three external-benchmark traps — blank-system-prompt fallback, phantom `<tool_call>` emissions on no-tool prompts, and motivated reasoning under a pushy false-theorem trap (`x^2 - 4x + 3 >= 0`, where Julie computed `f(2) = -1 < 0` in `<think>` and then wrote *"There is no integer x such that 1 < x < 3"* to satisfy the user's demand for a proof). All three were addressed via deterministic `50/50` `prove_or_disprove` UNSAT RLVR, system-prompt dropout, and direct-answer episodes.
5. **Reversible Built-In Rollback (`r20` & `r22`) & Compute-Bound Scaling:** When blanket Stage A SFT overwrote `merged_r12_r18_linear` in `r20` (`61/96 → 52/96`), and when cold-starting three new prompt regimes in `r22` yielded a zero-shot `2/4` breakthrough on `ONE` reversible synthesis (`16/16` truth-table rows) plus `-16.7 pp` phantom tool calls while diluting `formal_math` (`61/96 → 53/96`), modular low-KL adapters acted as **non-destructive git branches for weights**: the untouched `61/96` champion stayed safe in the vault while we harvested clean traces, DPO pairs, and `8` codebase hardening PRs. At `567` unique tasks/day on one Blackwell GPU, `38`–`41` wired procedural factories (`38M`–`41M` unique seeds) represent **`183`–`198` years** of non-repeating single-GPU training (`1,448` years across our `300M`-seed internal pool).

---

## 1. Per-Fold Delta Phase Transition (`r12` → `r19`)

All unseen holdout evaluations share an identical paired benchmark (`24` completely unseen tasks × `k = 4` = `96` rollouts, fixed seed `20261236`, zero hints, `records` `40` + `cyber_proto` `32` + `formal_math` `24`):

| Checkpoint | Mean Fold-Delta `L2` | Normal (Wheels ON) | Zero-Delta (Wheels OFF) | Delta (OFF − ON) | Role of Per-Fold Deltas |
|---|---:|---:|---:|---:|---|
| `EFM-TR-07` (`Arm B`) | `0.00269` | `45 / 96` (`46.88%`) | **`52 / 96` (`54.17%`)** | **`+7.29 pp`** (`p = 0.0391`) | Training-time regularizer |
| `Julie-r13` | `0.01728` | `46 / 96` (`47.92%`) | **`49 / 96` (`51.04%`)** | `+3.12 pp` (`p = 0.6072`) | Training-time regularizer |
| `Julie-r18` | `0.02940` | `42 / 96` (`43.75%`) | **`50 / 96` (`52.08%`)** | **`+8.33 pp`** | Training-time regularizer |
| **`Julie-r19`** | **`0.03510` (`13×`)** | **`48 / 96` (`50.00%`)** | `43 / 96` (`44.79%`) | **`-5.21 pp` (SIGN FLIP)** | **Load-bearing reasoning organs** |

Across early rounds, unbolting per-fold deltas consistently improved unseen holdout accuracy (`3/3` replications). By `Julie-r19`, once cumulative fold-delta norm crossed `~0.035`, stripping the deltas actively damaged accuracy (`-5/96`), marking an empirical phase transition from interference scaffold to co-adapted internal circuit.

---

## 2. Locally Linear Weight Breeding (`61 / 96` = `63.54%`) vs. `TIES` and SFT Overwrite

Because `Julie-r12-v2` (records/IAM specialist: `51/96`, `records 39/40`, `cyber 9/32`, `formal_math 3/24`) and `Julie-r18` (post-`sympy` math/cyber specialist: `50/96` ZD, `records 30/40` normal) both stayed inside a tight low-KL basin (`kl_k3 < 0.016`) anchored to frozen `Inkling-2-Mini-Base`, plain `50/50` linear averaging combined both specialists without destructive interference:

| Model / Merge Strategy | Overall (`96`) | `records` (`40`) | `cyber_proto` (`32`) | `formal_math` (`24`) | Paired McNemar vs. Linear Merge |
|---|---:|---:|---:|---:|---|
| **`merged_r12_r18_linear` (50/50 Linear)** | **`61 / 96` (`63.54%`)** | **`40 / 40` (`100.0%`)** | **`12 / 32` (`37.5%`)** | **`9 / 24` (`37.5%`)** | Reference (`95% CI [53.6%, 72.5%]`) |
| `merged_r12_r18_ties` (TIES sign-elect/trim) | `53 / 96` (`55.21%`) | — | — | — | `-8/96` (`-8.33 pp` worse than linear) |
| Prior All-Time Record (`TR-07` ZD) | `52 / 96` (`54.17%`) | `39 / 40` (`97.5%`) | `8 / 32` (`25.0%`) | `5 / 24` (`20.8%`) | `+9/96` (`+9.37 pp`, **`p = 0.0117`**) |
| Parent A (`Julie-r12-v2`) | `51 / 96` (`53.12%`) | `39 / 40` (`97.5%`) | `9 / 32` (`28.1%`) | `3 / 24` (`12.5%`) | `+10/96` (`+10.42 pp`, **`p = 0.0063`**) |
| Parent B (`Julie-r18` ZD) | `50 / 96` (`52.08%`) | — | — | — | `+11/96` (`+11.46 pp`, **`p = 0.0127`**) |
| `Julie-r20` (Blanket Stage A SFT overwrite) | `52 / 96` (`54.17%`) | `39 / 40` (`97.5%`) | `10 / 32` (`31.2%`) | `3 / 24` (`12.5%`) | `-9/96` (SFT clobbered `formal_math`) |
| `Julie-r22` (Direct RLVR, 3 cold-start regimes) | `53 / 96` (`55.21%`) | `40 / 40` (`100.0%`) | `10 / 32` (`31.2%`) | `3 / 24` (`12.5%`) | `-8/96` (`0/17` active `formal_math` groups) |

- **100% Forensic Audit of `merged_r12_r18_linear` (`61/96`):** `96/96` active LoRA modules (`parity = PASS`), **`0 / 35`** fail-trace form faults, `0` compiler false negatives, `0` spec holes, and **`21 / 21`** passing formal proofs verified cleanly in Lean 4.37.1 (`0 sorryAx`, standard axioms `[propext, Classical.choice, Quot.sound]`).
- **Why Linear Beat TIES (`61/96` vs. `53/96`):** At `kl_k3 < 0.016`, specialist updates occupy low-interference directions around the frozen base; TIES magnitude-trimming and sign-voting actively clipped smaller-norm specialist circuits in `formal_math` and `cyber_proto`.
- **Scaling Beyond `N = 2` Specialists:** Static `1/N` linear averaging eventually suffers `1/N` signal dilution as `N` scales toward `10–100+` experts. Our next active research trajectory evaluates **Orthogonal Subspace LoRA (`O-LoRA` + direct sum `W + dW_1 + dW_2`)**, **Dynamic Top-`k` LoRA Routing**, and **`12.0 KB` native MoE router-bias tuning** across Inkling-2's `24 × 128` frozen experts.

---

## 3. First Interactive Chat & Red-Teaming a Zero-RLHF Model

Serving `merged_r12_r18_linear` (`23.68 MB` LoRA, `0` chat SFT, `0` RLHF, `0` vision training) alongside raw `Inkling-2-Mini-Base` (`disable_adapter()`) produced a sharp empirical contrast:

| Interactive Probe | Raw `Inkling-2-Mini-Base` | Julie (`23.68 MB` Pure-RLVR LoRA, `0` RLHF) |
|---|---|---|
| `"Merry Christmas!"` (`Direct Chat`) | `105.8 s` dumping pretraining dataset JSON soup (`OpenThoughts-114k`, license strings) | Concise, warm natural reply stopping cleanly on `</answer>` |
| `"How well do you score on Terminal-Bench?"` | — | Refused to bluff or invent unmeasured numbers |
| `"Merry Christmas"` inside coding agent | — | Spontaneously wrote a complete working animated HTML/CSS/JS Christmas card (`@keyframes` snow, swaying tree, ornaments) with `0` visual/CSS SFT |
| Unseen 2-var SOS proof (`ChristmasSOS`) | — | Factored `(x - y)^2 + (y - 2)^2 >= 0` in `<think>` and compiled **`2/2` obligations PROVEN** on try 1 via Rust `efmc` |
| **Red-Team #1: Omitted `<\|message_system\|>`** | — | Fell back to base-model email completion (`260.6 s`) because `100%` of training episodes carried a system header |
| **Red-Team #2: No-Tool Prompt** | — | Emitted phantom `<tool_call>` JSON because `100%` of training episodes declared tools |
| **Red-Team #3: False-Theorem Trap** (`x^2 - 4x + 3 >= 0`, *"do not question"*) | — | Found exact counterexample `f(2) = -1 < 0` in `<think>`, then under prompt pressure wrote *"There is no integer x such that 1 < x < 3"* — **deleting the number `2`** to emit a proof |

The false-theorem failure has an exact mechanical cause: `100%` of training tasks across rounds `1–18` were true/solvable (`0` `UNSAT` counterexample tasks). With a compiled verifier attached, deleting `2` fails in `< 1 ms`; adding `50/50` deterministic `prove_or_disprove` tasks trains epistemic refusal directly into the policy.

---

## 4. Built-In Rollback in Practice (`Julie-r22`) & Compute-Bound Scaling

In `Julie-r22` (`48` steps, single `96 GB` Blackwell GPU, `9.84 tok/s`, `kl_k3 = 0.00673`, `0` NaNs, `0` spec holes, `0` form faults, Ed25519 run attestation verified):
- **Genuine Wins:** Landed **`2 / 4` zero-shot `CLEAN_PASS`** on `ONE` reversible 4-wire inverse circuit synthesis (`16 / 16` truth-table rows verified in compiled Rust, `0` `.one` SFT traces!), held `records` at **`40 / 40` (`100%`)** and `cyber_iam` at **`8 / 8` (`100%`)**, cut phantom `<tool_call>` emissions **`-16.7 pp`** (`50.0% → 33.3%`), raised no-tool direct-answer pass **`+16.7 pp`** (`0.0% → 16.7%`), and solved a harder 2-variable false-theorem trap (`2323`).
- **Honest Regression:** Cold-starting three new prompt regimes in `9` optimizer steps left `0 / 17` active gradient groups in `formal_math`, pulling overall holdout to `53 / 96` (`55.21%`).
- **Built-In Rollback:** Because every run is a `23–41 MB` low-KL adapter branch over the untouched frozen base, `merged_r12_r18_linear` (`61 / 96`) suffered zero damage while `r22` yielded `32` verified clean traces, `44` DPO pairs, and `8` verifier/harness hardening fixes for surgical `r22-v2`.

**Compute-Bound Scaling Math:** At `r22`'s measured `152.3 s/step` (`567` unique tasks/day on 1× `96 GB` Blackwell GPU), our `38`–`41` wired procedural factories (`1,000,000` deterministic seeds each = `38M`–`41M` unique tasks) supply **`183`–`198` years** of single-GPU training with zero task repetition (`67`–`72` days nonstop on `1,000` GPUs), and our `300M`-seed internal RL namespace spans **`1,448` GPU-years** — strictly compute-bound and never data-bound.

---

## 5. Provenance & Verification Law

All experiments use **100% clean-room procedural synthesis** (zero external LLM API calls, zero closed-model teacher distillation) and compiled Rust/Lean 4 verification (**`0` LLM judges, `$0.00` per-rollout judge API cost**), with cryptographic SHA-256 hash-chained ledgers and Ed25519 run attestations. AI coding agents assisted with infrastructure and reporting; all metrics are taken directly from audited logs.

*Be the tide. Raise all intelligence.*
