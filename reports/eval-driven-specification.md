# Eval-Driven Specification: From Prompt-Layer LLM Judges to Compiled Zero-Judge Specifications and Single-GPU RLVR

**Position Paper (EFM-PP-02)** · **English for Machines**  
**Date:** December 31, 2026  
**Author:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`), English for Machines  
**Zenodo DOI:** [`10.5281/zenodo.25850549`](https://doi.org/10.5281/zenodo.25850549) (Concept DOI: `10.5281/zenodo.25850548`)  
**Companion Position Paper:** [Who Defines the Reward?](./who-defines-the-reward.pdf) by Brian Kam (December 2026)  
**Companion Systems Capstone:** [EFM-TR-20: A Complete Single-GPU Sovereign RLVR Post-Training Stack](./20-complete-single-gpu-sovereign-rlvr-post-training-stack.md) ([DOI `10.5281/zenodo.25843162`](https://doi.org/10.5281/zenodo.25843162))  
**Primary Video Brief:** [EP71 — Eval-Driven Specification: What RLVR Is Actually For](https://www.youtube.com/watch?v=aaGidiUIdTM)  
**Artifacts & Open Commons:** [GitHub Storefront](https://github.com/ICodeService4u/english-for-machines) · [Kaggle (`13/13` Usability `10.0`)](https://www.kaggle.com/michaelspletstoser) · [PDF Version](./eval-driven-specification.pdf)

---

## Abstract

A first wave of AI engineering ("Eval-Driven Development") borrowed the vocabulary of Test-Driven Development to test application prompts with LLM-as-a-Judge rubrics. That framing solved casual "vibe checking," yet stops short on two fronts that now dominate frontier and open-weight AI: (1) model judges fail systematically on multi-turn procedural compliance and collapse under RL-scale rollout economics, and (2) prompt-layer evals treat models as immutable black boxes rather than compiling specifications directly into improved model weights.

We propose **Eval-Driven Specification (EDS)** as the unifying engineering discipline for the verifier era: **author the executable problem specification and standalone compiled deterministic verifier first**—with **zero external LLM API calls** in clean-room procedural synthesis, **zero closed-model teacher distillation**, and **`$0.00` per-rollout judge API cost**—so **one single artifact performs four jobs simultaneously**: (1) formalizes an unambiguous process-and-outcome contract, (2) serves as an honest, anti-cheat public benchmark, (3) educates domain builders on how to formulate verifiable agent problems rather than static trivia, and (4) acts as the exact reward compiler for single-GPU Reinforcement Learning with Verifiable Rewards (**RLVR**). Across `20` empirical technical reports ([EFM-TR-01](./01-zero-gradient-at-the-frontier.md)–[EFM-TR-20](./20-complete-single-gpu-sovereign-rlvr-post-training-stack.md)) and `822` open zero-judge tasks live across Kaggle, Harbor Hub, and Prime Intellect Environments Hub, we show how Eval-Driven Specification turns even seemingly "fuzzy" domains—regulatory prose, formal proofs, cyber safety protocols, 44 physical and biological science families across 4 realms, and high-resolution engineering drawings—into deterministic specs that lift raw open weights up to `89.58%` on a single GPU.

---

## 1. The Missing Paradigm: Why Old Benchmarks and App-Layer EDD Are Not Enough

Over the last fifteen years, machine-learning engineering moved through two distinct eras—and is now entering a third whose central abstraction most builders have not yet internalized:

```text
ERA 1 · DATA-DRIVEN ML (2012–2023)
  Artifact: Static CSV / labeled dataset  ->  Job: Train supervised model to climb leaderboard
  Legacy:   Classic Kaggle taught a generation how to optimize models on fixed data.

ERA 2 · APP-LAYER EVAL-DRIVEN DEVELOPMENT (2024–2026)
  Artifact: Static Q&A trivia + LLM-as-a-Judge rubrics  ->  Job: Prompt regression & API model picking
  Ceiling:  Saturates rapidly; judges leak procedural violations; treats model weights as fixed.

ERA 3 · EVAL-DRIVEN SPECIFICATION (2027+)
  Artifact: Clean-room parametric generator + compiled deterministic verifier (Rust / Lean 4)
  Four Jobs From One Artifact:
    [1] Formal Process Contract   [2] Zero-Judge Public Benchmark
    [3] Builder Education Commons [4] Single-GPU RLVR Weight Compiler ($0.00 judge API cost)
```

### The Benchmark Conceptual Gap

Most software engineers still picture an AI benchmark as a **static multiple-choice exam**—a fixed spreadsheet of questions and answer strings. Because they cannot conceptualize a benchmark as an **executable environment and formal contract for an agent to solve**, public platforms fill up with two low-signal extremes:

1. **Saturated static trivia and thin office suites:** In [EFM-TR-01](./01-zero-gradient-at-the-frontier.md), frontier models left only **`2 / 764` (`0.26%`)** reproducible fails (`~99.74%` frontier saturation) across `9` pre-audited multi-app synthetic companies. Without deep formal, visual, or algorithmic constraints, benchmarks lose training gradient almost immediately.
2. **Model-judged "vibe" rubrics that break under pressure:** In [EFM-TR-06](./06-procedural-grading-study.pdf) (*led by Brian Kam*, `720` multi-turn engineering traces containing `120` controlled procedural violations where the agent reached the right final number through a broken process), open-weight `Qwen3-VL-8B-Instruct` accepted **`80 / 120` (`66.7%`)** and `Qwen3-VL-32B-Instruct` accepted **`117 / 120` (`97.5%`)** via outcome bias / procedural false acceptance. Hosted reasoning `gemini-3.8-flash` rejected all `114 / 114` violations it resolved, yet failed operationally (`76 / 720 = 10.6%` schema abstentions, `2.3%` repeat flips, and **`>1,000×` higher latency**). Meanwhile, our standalone compiled Rust verifier and Python reference agreed on **`720 / 720` (`100.0%`)** at **`$0.00` per-rollout judge API cost**.

As Brian Kam argues in [Who Defines the Reward?](./who-defines-the-reward.pdf), whoever controls the reward specification controls what intelligence optimizes for. If that reward specification is an LLM judge with outcome bias, agents learn shortcuts; if it is a metered API call that abstains on `10.6%` of traces, it cannot power million-rollout RL.

---

## 2. Defining Eval-Driven Specification (EDS)

**Eval-Driven Specification** flips the polarity of AI development. Just as Test-Driven Development requires writing an executable test before writing application code, Eval-Driven Specification requires writing the **hermetic environment, parametric instance generator, and standalone compiled verifier** *before* prompting, evaluating, or post-training any model.

| Dimension | App-Layer Eval-Driven Dev (EDD) | **Eval-Driven Specification (EDS)** |
|---|---|---|
| **Primary Artifact** | Prompt template + static JSONL + LLM rubric | Parametric generator + compiled deterministic verifier (`Rust` / `Lean 4`) |
| **Grader Architecture** | LLM-as-a-Judge + regex assertions | Zero LLM judges (`$0.00` per-rollout judge API cost), anti-shortcut invariant checks |
| **Process Enforcement** | Outcome-biased (`117 / 120` leaks at `32B` in `TR-06`) | Full trajectory & proof-step verification (`720 / 720` exact agreement) |
| **Synthesis Provenance** | Often distilled from frontier teacher APIs | `100%` clean-room procedural synthesis (`0` external LLM calls, `0` closed teachers) |
| **Downstream Output** | Prompt tweaks & API vendor selection | **Direct weight compilation via RLVR** + public zero-judge benchmark commons |

### Even "Fuzzy" Domains Compile to Deterministic Specifications

A common objection is that deterministic verification only works for toy competitive programming or arithmetic. Our open benchmark commons (`13` suites, `822` verified tasks) demonstrates five real-world domains where Eval-Driven Specification eliminates LLM judges entirely:

1. **Proof-Carrying Regulatory & Safety Prose (`EFM-IR v0.1`):** Instead of asking a model judge whether a compliance audit "sounds right," the agent emits structured proof-carrying claims verified by compiled Rust `efm-ir` in **`<0.15 ms`**, blocking **`364 / 364` (`0` bypasses)** adversarial shortcut probes.
2. **Formal Mathematical & Scientific Theories ([EFM-TR-05](./05-single-gpu-formal-proof-rlvr.md), `Formal Math v0.1–v0.3`, `Physics-Theory`, `Astrophysics-Theory`, `Chem-Theory`, `Mathlib-Leaner`):** Compiled zero-dependency Rust `efmc` (plus native Mathlib 4 / Leaner `0.7.0` kernel verification for `Mathlib-Leaner`) checks formal proof obligations **`24.8×` faster** wall-clock (`~99×` per core) with **`100%` `0-sorryAx`** soundness under live Lean 4.
3. **Defensive Cybersecurity Specifications (`Cyber Protocol v0.1`):** `23` refusal-free defensive protocol specifications (`104` Lean 4 sub-obligations) checking rate-limiters, BFT quorum slashing, IAM trust lattices, and anti-jamming bounds.
4. **44 Physical & Biological Discovery Families Across 4 Realms ([EFM-TR-11](./11-as-below-so-between-so-above-33-rust-24-lean4.md)–[TR-12](./12-biology-neural-dynamics-mind-11-rust-8-lean4.md), extending [TR-10](./10-desktop-discovery-forge-reversible-qca-bell-one.md)):** `44` zero-dependency Rust environments spanning Quantum Mechanics (`Micro`), Condensed Matter (`Meso`), General Relativity/Astrophysics (`Macro`), and Neural Dynamics/Biology (`Bio/Mind`) plus `32` standalone Lean 4.37.1 files—minting unlimited parameterized unseen instances cleanly.
5. **High-Resolution 3D + 2D Engineering Drawings ([EFM-TR-02](./02-no-planted-traps-4k-schematics.md) co-authored with `brian1001-work`, [TR-04](./04-project-laura-vision-tower-lora-disentanglement.md), [TR-18](./18-phase-c-vlm-dr-grpo-desa-spectral-multimodal-merge.md), `BSP3-0101`):** Real `0 B`-EXIF visual drawings graded by deterministic geometric, tolerance, and seismic-clearance verifiers (`0 / 350` exploit bypasses on `BSP3-0101`; `10 / 43` verified frontier fails on 4K schematics in `TR-02`).

---

## 3. What We Actually Use RLVR For: Specifications as a Weight Compiler

Outside specialized RL labs, many practitioners still ask: *"If I already have a great eval, why do I need RLVR?"*

Under Eval-Driven Specification, the answer is one sentence: **RLVR is the compiler that turns an executable specification directly into improved open-weight checkpoints—without human preference raters, without LLM judges, and without closed-model teacher distillation.**

Our empirical campaign ([EFM-TR-05](./05-single-gpu-formal-proof-rlvr.md) and capstone [EFM-TR-20](./20-complete-single-gpu-sovereign-rlvr-post-training-stack.md)) proved this spec-to-weights loop end-to-end on single-GPU hardware:

- **Single `24 GB` L4 Proof-of-Concept ([EFM-TR-05](./05-single-gpu-formal-proof-rlvr.md), co-authored with `brian1001-work`):** Compiled Rust `efmc` lifted Apache-2.0 `Qwen2.5-7B-Instruct` from `0 / 80 → 54 / 80` (SFT) → **`61 / 80` (`76.25%`)** online GRPO in `20.58` Colab compute units, with **`68 / 68` (`100.0%`)** passing live Lean 4 at `0 sorryAx`.
- **Complete 5-Layer Single-GPU Stack on Raw Base Weights ([EFM-TR-20](./20-complete-single-gpu-sovereign-rlvr-post-training-stack.md), `96 GB` Blackwell GPU):** Starting from raw untouched `thinkingmachines/Inkling-2-Mini-Base` (`0` chat SFT, `0` RLHF), Eval-Driven Specifications trained **Julie** into three zero-forgetting production cartridges slotted directly onto frozen raw base weights via `dynamic_top_1` routing (`exact 0.00 pp` trunk forgetting, `100.0%` verified blind routing `44 / 44` and `68 / 68`):
  1. **Text / Formal Proofs / Records (`merged_r12_r18_linear`, `TR-07`, `09`):** **`61 / 96` (`63.54%`)**, including **`40 / 40` (`100.0%`)** multi-file records, stabilized by disposable `Per-Fold Delta` training wheels (`10.1×` lower KL) unbolted to `Zero-Delta` at inference (`46.88% → 54.17%`, `p = 0.0391`).
  2. **44-Family 4-Realm Scientific Discovery (`step3b_grpo_adapter`, `TR-17`):** `88`-step clean-room Rust-oracle Python RFT flipped `run_python` from **`0.0% → 93.18%`** (multiplying Quantum `3.75×`) before `64`-step online strict-binary `Dr. GRPO` reached **`97 / 176` (`55.11%`, `p = 0.001868`)**.
  3. **High-Res Engineering VLM (`mme_4k`, `1920×1280`) + Readiness (`merged_multimodal_desa`, `TR-18`, `19`):** Pure text RLVR transferred **`+39.58 pp`** zero-shot into vision (`15 / 48 → 34 / 48`, `p = 0.000546`), `24`-step binary `Dr. GRPO` climbed to **`43 / 48` (`89.58%`, `+58.33 pp` vs. raw base, `p = 5.774e-8`)**, and zero-retrain `DESA` spectral merging beat linear averaging `52 / 67` vs. `45 / 67` (`0.00 pp` vision loss, `12 / 12` CAD steel PCB, all-time Julie `9 / 19` readiness high).
- **Serving-Stack Verification ([EFM-TR-04](./04-project-laura-vision-tower-lora-disentanglement.md), led by Brian Kam):** Because one missing vLLM flag silently dropped `192` vision LoRA tensors and hid **`+24.2 pp`** (`p = 2.2 × 10⁻¹⁹`), Eval-Driven Specification also audits live serving parity (`0.00e+00` in-process diff) before any benchmark or training score is trusted.

---

## 4. A Five-Step Blueprint for Authoring Eval-Driven Specifications

To bring Eval-Driven Specification to open platforms like **Kaggle Benchmarks**, **Harbor Hub**, and **Prime Intellect Environments Hub**, domain engineers do not need a 500-GPU cluster. Every clean-room specification follows five concrete engineering gates:

1. **Specify the Invariant, Not the Phrasing (Fair-Grading Law):** Define failure strictly as a **wrong value, broken physical/logical invariant, or violated process rule**—never brittle string formatting or wording of a correct answer. Every untouched workspace MUST score `0.000`, and every canonical oracle MUST score `1.000`.
2. **Compile the Verifier Hermetically (`0` LLM Judges):** Package verification as a standalone, deterministic, network-isolated binary (`network_mode = "no-network"`, separate verifier environment) running in milliseconds at `$0.00` per-rollout judge API cost.
3. **Parameterize Into Disjoint Splits:** Build a clean-room procedural generator (`0` external LLM API calls) with cryptographically separated seed spaces so public benchmark demos (`PUBLIC_STOREFRONT`) never contaminate internal RL pools (`INTERNAL_RL_POOL`) or private holdouts.
4. **Red-Team Against Shortcuts and Prompt Hints Before Evaluating Models:** Run adversarial shortcut bots (`0 / 364` on `EFM-IR`, `0 / 350` on `BSP3-0101`), blind visual QA for multimodal specs, and hint-surface scrubs (`19` subtle prompt hints scrubbed before `TR-17` Step 3b).
5. **Audit Raw Traces 100% Before Publishing Numbers:** Inspect raw trajectories for verifier false negatives, external API timeouts, `sorryAx`/axiom smuggling, and silent serving-flag mismatches (`TR-04`) before reporting any leaderboard pass rate or RL lift.

---

## 5. Bringing Eval-Driven Specification to Kaggle and the Open Commons

Classic Kaggle standardized **data-driven machine learning** for a generation of builders. The verifier era needs the same public commons—and the same shared educational vocabulary—for **Eval-Driven Specification**.

English for Machines has already placed the foundational open commons live across three public hubs:
- **Kaggle (`13 / 13` Datasets at Usability `10.0`, `1,018+` downloads, `5` live zero-judge Kaggle Benchmarks):** spanning Enterprise & Science Records (`627` tasks), Formal Math `v0.1–v0.3`, Physics-Theory, Astrophysics-Theory, Chem-Theory `v0.1–v0.2`, Mathlib-Leaner `v0.1–v0.2`, Cyber Protocol `v0.1`, Proof-Carrying Prose (`EFM-IR v0.1`), and 3D+2D Nuclear Seismic Clearance (`BSP3-0101`).
- **Harbor Hub & Prime Intellect Environments Hub (`822` verified tasks, `12` packaged Prime Hub environments, `197+` installs):** hermetic no-network containers ready for both public benchmarking and single-GPU RLVR.
- **Open Scholarly Archive (`20` Technical Reports, `16` empirical CERN Zenodo DOIs + this Position Paper):** every positive result and every falsified shortcut documented verbatim in [ICodeService4u/english-for-machines](https://github.com/ICodeService4u/english-for-machines).

Agents are becoming abundant. **Executable specifications and cheat-proof deterministic verifiers are the lasting bottleneck.** Write the spec first, verify in compiled code, publish openly, and compile into sovereign open weights.

---

*English for Machines — Be the tide. Raise all intelligence.*
