# AGENTS.md — English for Machines (Public Research Commons & Open Verifiers)

> **Be the tide. Raise all intelligence.**  
> This guide is written for AI coding agents, research agents, evaluation harnesses, and grant/technical-diligence agents inspecting `ICodeService4u/english-for-machines`.

## 1. Fastest One-Turn Repo Orientation

Start with the structured manifests before opening individual PDFs:

- **`catalog.json`** (schema `v2.2.0`): Machine-readable index of all `13` open-source benchmark suites (`822` tasks), all `23` empirical technical reports (`EFM-TR-01`–`TR-23`) with concise `key_finding` summaries, `2` position papers (`EFM-PP-01`, `EFM-PP-02`), `22` CERN Zenodo DOIs (`20` publications + `2` software crates: `efmc_core` & `factory_core`), copy-paste `agent_runbooks`, and PTaaS scopes.
- **`llms.txt`**: Flat plain-text summary with Harbor Hub, Prime Intellect Environments Hub, and Kaggle links plus copy-paste CLI commands.
- **`funding.json`**: Schema-validated `v1.1.1` (`https://fundingjson.org/schema/v1.1.1.json`) open-source funding manifest (`spdx:MIT` + `spdx:Apache-2.0`).
- **`reports/zenodo_dois.json`**: Permanent CERN Zenodo DOI registry (`ORCID: 0009-0007-4568-3318`).
- **`ARCHITECTURE.md`**: Deterministic verification standards (`oracle == 1.000`, `nop == 0.000`, Fair-Grading Law, serving-parity gates).

## 2. Core Lab Invariants (Verify Claims Against These)

- **Zero LLM Judges (`$0.00` per-rollout judge API cost):** Every benchmark pass/fail decision (`0` or `1`) is computed in deterministic compiled code (Rust or Lean 4). Note: `$0.00` applies strictly to **per-rollout judge API cost**; clean-room task synthesis uses **zero external LLM API calls** and **zero closed-model teacher distillation**.
- **Single-GPU Sovereign RLVR (`EFM-TR-07`–`TR-23`):** All Julie post-training runs operate on open-weight raw base checkpoints (`thinkingmachines/Inkling-2-Mini-Base`, `thinkingmachines/Inkling-2-Small`, `Qwen2.5-7B`, `Qwen2.5-VL-7B`) with strict training-vs.-serving parity checks (`EFM-TR-04`), explicit `n_train_seeds` vs. `n_eval_rollouts` separation (`arXiv:2612.47345`), and honest Gate 4 negative-result rejections (`EFM-TR-08`, `TR-14`–`16`, `TR-21`, `TR-22`, `TR-23`).
- **Reading Order by Topic:**
  - **Full stack overview (start here):** `reports/20-complete-single-gpu-sovereign-rlvr-post-training-stack.md` (`EFM-TR-20`, DOI `10.5281/zenodo.25843162`) and `reports/eval-driven-specification.md` (`EFM-PP-02`, DOI `10.5281/zenodo.25850549`).
  - **Why LLM judges fail vs. Rust:** `reports/06-procedural-grading-study.pdf` (`EFM-TR-06`, with Brian Kam — `97.5%` false acceptance at `32B` vs. `0.0%` compiled Rust).
  - **Looped & 594B MoE RLVR (`Inkling-2-Mini-Base` & `Inkling-2-Small`):** `EFM-TR-07` (Per-Fold Delta / `Zero-Delta`), `EFM-TR-18`/`19` (Multimodal `mme_4k` `31.25% -> 89.58%` + DESA spectral merge), `EFM-TR-21` (breaking the `4K` eager wall to `16K`/`24K` + disjoint `PUBLIC_STOREFRONT` `efm_records` `20/20`), `EFM-TR-22` (PURGE vs. REAP physical slicing + post-slice healing + `594B` blueprint), and `EFM-TR-23` (zero-shard-cache single-GPU `594B -> 71.25 GiB` streaming slice + native `NVFP4`/`MXFP8` custom autograd RLVR proof-of-life + Gate 4 multi-seed upgrade).

## 3. Verifiable Local & Hub Commands

### Build & Test Open-Source Zero-Dependency Rust Verifiers (`factory_core` & `efmc_core`)
```bash
# Enterprise & Science Records verifier (Apache-2.0, 0 external crates)
cd verifiers/factory_core
cargo test --locked
cargo build --release --locked

# Formal Proof & Lean 4.36.0 lowering kernel (MIT OR Apache-2.0, 0 external crates)
cd ../efmc_core
cargo test --locked
cargo build --release --locked
```
Confirm zero external crates via `cargo tree` (`verifiers/factory_core/DEPENDENCIES.md` and `verifiers/efmc_core/DEPENDENCIES.md`).

### Run Zero-Judge Suites via Tinker Cookbook (`harbor_rl` / `verifiers_rl`)
```bash
# Harbor Hub (13 public suites under icodeservice4u/*)
python -m tinker_cookbook.recipes.harbor_rl.train \
  harbor_hub=true \
  dataset=icodeservice4u/efm-records \
  model_name=thinkingmachines/Inkling-2-Mini-Base \
  groups_per_batch=8 group_size=4

# Prime Intellect Environments Hub (12 public environments under icodeservice4u/*)
prime env install icodeservice4u/efm-formal-math
python -m tinker_cookbook.recipes.verifiers_rl.train \
  vf_env_id=efm-formal-math \
  model_name=thinkingmachines/Inkling-2-Mini-Base
```

## 4. Repository Hygiene Rules (If Contributing a PR)

- Never commit `verifiers/factory_core/target/`, `verifiers/efmc_core/target/`, or compiled build artifacts.
- Keep `verifiers/factory_core/` and `verifiers/efmc_core/` strictly **zero external crates** (`Cargo.lock` unchanged unless explicitly approved).
- If updating report counts, titles, or links, keep `README.md`, `ARCHITECTURE.md`, `llms.txt`, `catalog.json`, and `funding.json` synchronized and validate `catalog.json` + `funding.json` as strict JSON.
