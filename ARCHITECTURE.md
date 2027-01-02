# Verification Architecture — English for Machines

> *telescopes for astronomy*  
> *microscopes for biology*  
> *code for computers*  
> *prose for machine minds*  
>
> — English for Machines

This document summarizes the deterministic verification and sovereign RLVR engineering standards shared across English for Machines' open-source benchmark commons (`13` suites / `822` verified tasks), sovereign open-weight post-training (**Julie**), and Post-Training as a Service (PTaaS) engagements.

## 1. Zero LLM Judges — Deterministic Code Verification Only

Every task pass/fail decision (`0` or `1`) is decided entirely in deterministic compiled code (**`$0.00` per-rollout judge API cost**, **`0` external LLM API calls** in clean-room procedural synthesis, **`0` closed-model teacher distillation**), with strict binary (`0.0`/`1.0`) evaluation and optional hard-guarded partial RLVR shaping where `passed == True` iff `reward == 1.0`:

- **Compiled Zero-Dependency Rust (`factory_core` — open-sourced under [`verifiers/factory_core/`](./verifiers/factory_core/)):** Enterprise and science records suites (`627` tasks) ship with a self-contained Rust grader (`cargo build --release --locked`, `0` external crates) that verifies workspace SHA-256 digests, parses exact integer/fixed-point figures without IEEE-754 float drift, checks simulated app states, and runs identically across Linux, macOS, and Windows.
- **Clean-Room Formal Proof Checker + Lean 4 Kernel ([`verifiers/efmc_core/`](./verifiers/efmc_core/) — open-sourced under `MIT OR Apache-2.0`, `0` external crates + Mathlib 4 / Leaner `0.7.0`):** Formal math, defensive protocol safety, theoretical physics, astrophysics, and theoretical chemistry suites pair a millisecond zero-dependency Rust front-end (`31 ms` vs `23.8 s` on a 6-proof suite; `24.8×` wall-clock / `~99×` per-core over 4-worker Lean 4 on 68 proofs) with full zero-sorry Lean 4 kernel verification (`0 sorryAx`, standard axioms `[propext, Classical.choice, Quot.sound]` only) and a tokenized statement-signature lock; `Mathlib-Leaner v0.1–v0.2` verify directly against the native Mathlib 4 + Leaner `0.7.0` kernel without `efmc`.
- **Proof-Carrying Prose (`EFM-IR`):** Regulatory and safety audit tasks compile structured evidence claims through a zero-dependency Rust IR checker (`< 0.15 ms`, `0 / 364` shortcut bypasses, `0` LLM judges).
- **Reversible Circuit & Scientific Discovery Verifiers (`onec` + Pure Lean 4.37.1):** Zero-free reversible circuit synthesis (`onec`, `0.27 ms` in-process / `6.6–7.1 ms` CLI) and parameterized 4-Realm Quartet (Micro/Meso/Macro/Bio) & extremal combinatorics verifiers check exact bijections, rational bounds (`u128`), and algebraic witnesses across `44/44` families with `32/32` archived Lean 4.37.1 reference templates.
- **Multiplicative 4K Multimodal Grading (`mme-grader`):** Vision-language engineering audits (`3840x2400` exhibits + archived governing docs) compute `reward = M_final * M_visual * M_search * M_interleaving` with hard `0.0` anti-gaming guards on ungrounded guesses, hedging, and oversized crops (`0 / 350` exploit bypasses on `BSP3-0101`).

## 2. Proven Both Ways & Fair-Grading Law (Zero Form-Fault Poison)

Before any benchmark task or RLVR factory ships:
1. **Reference Pass (`oracle == 1.000`):** The canonical reference solution passes every check (`reward = 1.0`).
2. **Untouched Fail (`nop == 0.000`):** An untouched workspace or no-tool run fails (`reward = 0.0`).
3. **Fair-Grading Law (Wrong Value Only):** Every failure is forensically audited to be a genuinely wrong value, missing state transition, or invalid proof — never a formatting mismatch, phrasing nitpick, or brittle parser glitch that would poison RLVR gradients.
4. **Hermetic Isolation:** Public Harbor Hub and Prime Intellect Environments Hub suites run offline (`network_mode = "no-network"`, `verifier.environment_mode = "separate"`) with compiled binaries and zero leaked answer keys.

## 3. Sovereign Open-Weight Post-Training (`Julie`) & Clean-Room Provenance

All in-house sovereign RLVR runs (`EFM-TR-04`, `05`, `07`–`09`, `13`–`23`) operate under strict clean-room rules:
- **Zero closed-model distillation:** Training corpora and online RLVR rollouts use zero outputs from closed proprietary APIs — strictly open-weight models (`Inkling-2-Mini-Base`, `Inkling-2-Small`, `Qwen2.5-7B`, `Qwen2.5-VL-7B`) graded by compiled deterministic verifiers.
- **Training-vs-Serving Parity & Multi-Seed Gates:** Every checkpoint passes strict PyTorch-vs-serving logit/parity checks before any evaluation score is logged (`EFM-TR-04`, `EFM-TR-07`, `EFM-TR-19`, `EFM-TR-20`, `EFM-TR-21`, `EFM-TR-22`, `EFM-TR-23`), alongside cryptographic SHA-256 run ledgers, explicit `n_train_seeds` vs. `n_eval_rollouts` separation (`arXiv:2612.47345`), and held-out McNemar promotion gates (`EFM-TR-08`, `EFM-TR-14`–`23`).

## 4. Machine-Readable Discovery

Research teams, evaluation harnesses, and agents can inspect all `13` open-source suites (`822` verified tasks), `23` technical reports (`EFM-TR-01`–`23`), `2` position papers (`EFM-PP-01`, `EFM-PP-02`), `17` CERN Zenodo DOIs, open-source funding manifest, and PTaaS engineering scopes directly via:
- [`AGENTS.md`](./AGENTS.md) (quickstart & navigation guide for coding and research agents)
- [`llms.txt`](./llms.txt) (plain-text index + copy-paste CLI runbooks)
- [`catalog.json`](./catalog.json) (structured JSON index with per-report `key_finding` metrics and `agent_runbooks`)
- [`funding.json`](./funding.json) (schema-validated `v1.1.1` FLOSS/fund open-source funding manifest)
