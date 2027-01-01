# Why Programmatic Tool Calling Failed in Single-GPU 4K RLVR: Context-Budget Cliffs, Prompt-Tax Accounting, and Clean Opt-In Rollback

**Technical Report EFM-TR-08** · **English for Machines (Julie Sovereign RLVR Lineage)**  
**Date:** December 24, 2026  
**Author:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`), English for Machines  
**Zenodo DOI:** [`10.5281/zenodo.25817833`](https://doi.org/10.5281/zenodo.25817833)  
**Companion Reports:** [EFM-TR-01](./01-zero-gradient-at-the-frontier.md) · [EFM-TR-02](./02-no-planted-traps-4k-schematics.md) · [EFM-TR-03](./03-domains-are-dead-generalist-reasoning-stack.md) · [EFM-TR-04](./04-project-laura-vision-tower-lora-disentanglement.md) · [EFM-TR-05](./05-single-gpu-formal-proof-rlvr.md) · [EFM-TR-06 (PDF)](./06-procedural-grading-study.pdf) · [EFM-TR-07](./07-per-fold-delta-lora-looped-transformers.md) · [EFM-TR-09](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md)  
**Artifacts & Reproducibility:** [Storefront & Open Benchmarks](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./08-programmatic-tool-calling-4k-context-cliff.pdf)

---

## Abstract

Programmatic Tool Calling (PTC) inside a persistent per-episode Python runtime has emerged as a high-leverage agent harness on long-context frontier models (`32K–128K` context windows). We implemented a hardened, zero-crash persistent Python PTC runtime (isolated `-I -S` execution with audit hooks, preloaded symbolic math, and adversarial sandbox tests passing) behind an opt-in flag inside our single-GPU sovereign RLVR training loop (**Julie**, built on `thinkingmachines/Inkling-2-Mini-Base`, `4,096`-token context budget, `1× 96 GB` RTX PRO 6000 Blackwell GPU, `100%` clean-room procedural synthesis with zero external LLM API calls and `$0.00` per-rollout judge API cost).

In a controlled paired-seed promotion gate (`96` completely unseen holdout rollouts per arm across `24` tasks × `k = 4`, identical seed `20261236`), **our promotion gate rejected PTC (`AB_REJECTED`)**:

1. **Overall unseen strict binary pass rate dropped `-8.33 pp`:** Baseline (`Julie-r15`, PTC OFF) scored **`45 / 96` (`46.88%`, 95% Wilson CI `[37.21%, 56.78%]`)** vs. Treatment (`Julie-r17`, PTC ON) **`37 / 96` (`38.54%`, 95% CI `[29.43%, 48.54%]`)** — paired exact two-sided McNemar `p = 0.1153` (`14` baseline-only wins vs. `6` treatment-only wins).
2. **Zero sandbox bugs, `5.0×` context-limit explosion:** Forensic audit of all `190` Stage B RLVR traces recorded **`0` PTC runtime crashes** and **`0` symbolic-math import errors**. Instead, fixed PTC API prompt and scaffolding overhead caused `4,096`-token `context_limit` aborts to explode **`5.0×`** overall (**`4 / 96 = 4.2%` → `20 / 96 = 20.8%`**) and **`4.75×`** on hard formal-math and defensive-cyber proofs (**`4 / 56 = 7.1%` → `19 / 56 = 33.9%`**), collapsing `formal_math` from `7 / 24` (`29.2%`) down to `1 / 24` (`4.2%`).
3. **Asymmetric prompt tax (`3.16%` adoption vs. `100%` tax):** Across `190` online RLVR traces after 1-epoch clean-room warm-up, Julie invoked programmatic `efm.*` helpers on only **`6 / 190` episodes (`3.16%`)**, meaning `96.84%` of rollouts paid the fixed context overhead without collecting multi-turn savings.
4. **Honest scientific caveat & hardware throughput audit:** Because `r15` and `r17` also differed in Stage A warm-up mix and training seed batch, we report this explicitly as an empirical Gate 4 rejection field note pending a frozen-checkpoint `4K` vs. `16K` context-crossover ablation. Alongside the A/B, hardware profiling (§4.1) documented a **`3.8–3.9×` compute-unit-per-decoded-token penalty** (and per-step at matched decode length) on `A100-SXM4-80GB` (`2.46 tok/s @ 13.10 CU/hr`) versus `RTX PRO 6000 Blackwell 96 GB` (`8.79–9.05 tok/s @ 12.35 CU/hr`; `3.90×` at `9.05 tok/s`) on eager-attention looped MoE decoding.

Publishing negative promotion-gate results alongside wins illustrates why harness scaffolding is never free: every token spent documenting a richer runtime directly subtracts from reasoning headroom under tight single-GPU context budgets.

---

## 1. Motivation & Hardened Opt-In Implementation

Across our first 15 sovereign RLVR rounds on `Inkling-2-Mini-Base`, stateless JSON tool-call loops required `5` to `8` sequential turns per formal proof or protocol verification task. Replacing stateless tool calls with a persistent per-episode Python runtime exposing read, write, and compiled-verifier check primitives promised to compress multi-turn trial-and-error into single-turn programmatic scripts.

Under our **4-Gate Research Decision Rule**, we implemented persistent Python PTC strictly behind an opt-in configuration flag (`default = false`) with three engineering safeguards:

- **Hardened Sandbox Isolation:** Executed inside `-I -S` isolated Python processes with audit hooks and an allowlisted module finder preloading `sympy` while blocking training frameworks, internal harness packages, network access, and frame inspection.
- **Clean-Room Stage A Warm-Up (`0` Closed-Model Traces):** 1-epoch supervised warm-up (`136` verified clean-room trajectories combining `68` deterministic PTC oracle scripts and `68` harvested prior-round winning trajectories, zero external LLM API calls, zero closed-model teacher distillation).
- **Stage B Online Dr. GRPO (`48` Steps):** Ran on a single `96 GB` Blackwell GPU (`kl_k3 = 0.00900`, `parity_status = PASS`, `0` NaNs, `0` passing `sorryAx`, `58 / 190 = 30.5%` training clean pass rate across `190` valid traces out of `192` rollout slots; `2` slots dropped prior to trace scoring).

---

## 2. Paired Unseen Holdout Verdict (`96` Rollouts per Arm)

Both arms were evaluated on the identical frozen unseen holdout suite (`24` tasks × `k = 4` = `96` rollouts, paired seed `20261236`, zero hints, compiled Rust and Lean 4 verifiers at `$0.00` per-rollout judge API cost):

| Metric / Domain (`Normal` Mode, Fold Deltas ON) | Baseline (`Julie-r15`, PTC OFF) | Treatment (`Julie-r17`, PTC ON) | Delta |
|---|---:|---:|---:|
| **Overall Strict Binary Pass** | **`45 / 96` (`46.88%`)** | **`37 / 96` (`38.54%`)** | **`-8 / 96` (`-8.33 pp`)** |
| Enterprise & Science `records` (`40`) | `34 / 40` (`85.0%`) | `31 / 40` (`77.5%`) | `-3` (`-7.5 pp`) |
| Defensive `cyber_proto` (`32`) | `4 / 32` (`12.5%`) | `5 / 32` (`15.6%`) | `+1` (`+3.1 pp`) |
| `formal_math` (`24`) | **`7 / 24` (`29.2%`)** | **`1 / 24` (`4.2%`)** | **`-6` (`-25.0 pp`)** |
| `t4_extremal` Hard Subset (`8`) | **`5 / 8` (`62.5%`)** | **`0 / 8` (`0.0%`)** | **`-5` (`-62.5 pp`)** |
| Clean `finish` Stops | `89 / 96` (`92.7%`) | `75 / 96` (`78.1%`) | `-14` (`-14.6 pp`) |
| **`4,096`-Token `context_limit` Aborts** | **`4 / 96` (`4.2%`)** | **`20 / 96` (`20.8%`)** | **`+16` (`5.0×` surge)** |
| Hard `cyber + math` `context_limit` Aborts (`56`) | **`4 / 56` (`7.1%`)** | **`19 / 56` (`33.9%`)** | **`+15` (`4.75×` surge)** |

- **Paired Contingency Table (`n = 96`):** `both_pass = 31`, `baseline_only = 14`, `treatment_only = 6`, `both_fail = 45` (exact two-sided McNemar `p = 0.1153`).
- **Notable Bright Spot:** Treatment recorded our first unseen pass on `cyber_rate_limiter_dos` (`1 / 8`, confirmed in the paired holdout ledger), which also persisted as the first non-PTC pass in the subsequent `Julie-r18` checkpoint (`1 / 8`).
- **Promotion Gate Verdict:** **`AB_REJECTED`** — keep PTC `default = false` under `4,096`-token single-GPU budgets.

---

## 3. Root-Cause Forensics: The `3.16%` Adoption vs. `100%` Prompt Tax Trap

Inspecting 100% of training and holdout traces ruled out software bugs:

1. **Zero runtime failures:** `0 / 190` sandbox crashes and `0 / 190` symbolic-math import errors across Stage B.
2. **Low cold-start adoption (`3.16%`):** After 1 epoch of clean-room warm-up, Julie invoked programmatic `efm.*` helpers on only **`6 / 190` Stage B episodes (`3.16%`)**, continuing to rely on familiar standard tool calls on `96.84%` of rollouts.
3. **Fixed token tax hits long proofs hardest:** Every single episode paid the PTC prompt specification and helper schema overhead up front. Inside a `4,096`-token window, losing several hundred prompt tokens pushed long formal-proof derivations directly off the truncation cliff (`33.9%` of hard `cyber + math` rollouts aborted at `context_limit`), collapsing `t4_extremal` from `5 / 8` to `0 / 8`.

---

## 4. Clean Opt-In Rollback & Preserved Infrastructure Gains

Because PTC was gated strictly behind an opt-in flag:

- **Zero wasted lineage:** We rolled back to `Julie-r15` (`45 / 96` Normal mode) with zero weight contamination and launched `Julie-r18` cleanly without PTC prompt overhead, immediately dropping `context_limit` aborts `5.0×` back down to `4 / 96`. Under identical Normal mode, `Julie-r18` scored `42 / 96` (`43.75%`, with `formal_math` under-sampled mid-run), while unbolting per-fold deltas (`Zero-Delta`, `EFM-TR-07`) lifted `Julie-r18` to **`50 / 96` (`52.08%`)** — which then became one parent of our `61 / 96` (`63.54%`) linear-merge champion ([EFM-TR-09](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md)).
- **Surrounding upgrades kept active:** Safe `-I -S` `sympy` preloading, per-family saturation throttling to prevent intra-domain collapse, and verifier form-fault fixes all stayed live on `main`.
- **Dormant Crossover Readiness:** Keeping PTC tested and dormant (`default = false`) lets us run an exact frozen-checkpoint `4K` vs. `16K` context-crossover experiment as soon as sequence length scales past `8,192` tokens.

### 4.1 Hardware Throughput & Compute-Unit Audit

Alongside the PTC gate, profiling eager-attention looped MoE decoding on `Inkling-2-Mini-Base` under identical `4K` single-GPU rollout settings quantified a **`3.8–3.9×` compute-unit-per-decoded-token penalty** (and per-step at matched decode length) on `A100-SXM4-80GB` versus `RTX PRO 6000 Blackwell 96 GB`:

| GPU Runtime | Billing Rate | Measured Decode Throughput | Relative CU / Decoded Token |
|---|---:|---:|---:|
| **`NVIDIA RTX PRO 6000 Blackwell` (`96 GB`)** | `12.35 CU/hr` | **`8.79–9.05 tok/s`** | **`1.00×` (baseline)** |
| `NVIDIA A100-SXM4` (`80 GB`) | `13.10 CU/hr` | `2.46 tok/s` | **`3.79×–3.90×` penalty** |

---

## 5. Honest Limitations & Provenance Disclosure

- **Scope caveat:** `Julie-r15` and `Julie-r17` differed in Stage A warm-up mix and Stage B training seeds in addition to the PTC flag, and overall paired accuracy delta (`-8.33 pp`) did not cross `p < 0.05` (`p = 0.1153`), whereas the `5.0×` `context_limit` abort surge (`4/96 → 20/96`) is stark. We therefore classify this as a live promotion-gate rejection rather than an isolated single-variable theorem.
- **Provenance:** 100% clean-room procedural synthesis (`0` external LLM API calls, `0` closed-model teacher distillation) and compiled Rust/Lean 4 verification (`0` LLM judges, `$0.00` per-rollout judge API cost). AI coding agents assisted with harness engineering and analysis; all numbers reflect direct logged runs audited by the author.

*Be the tide. Raise all intelligence.*
