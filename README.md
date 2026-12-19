# English for Machines

> *telescopes for astronomy*  
> *microscopes for biology*  
> *code for computers*  
> *prose for machine minds*  
>
> — English for Machines

**Code-graded RL environments and verified agent traces for reinforcement learning with verifiable rewards (RLVR), offline SFT/DPO, and deterministic AI agent evaluation.**

Every environment ships as a Docker-packaged MCP runtime with a deterministic code verifier (**standalone compiled Rust** or **Lean 4 formal kernel**, with **0 LLM judges**) and a **runnable free sample** on [DataVendor](https://datavendor.ai) so teams can run the grader locally before buying.

- **Open-Source Benchmarks (Harbor Hub + Kaggle Benchmarks, 9 Suites / `782` Tasks, 0 LLM Judges):**
  - **EFM Mathlib-Leaner v0.1 (`10` Full Mathlib 4 + Leaner `0.7.0` Proof Tasks, `M01`–`M10`, 0 `sorryAx`):** [Harbor Hub (`icodeservice4u/efm-mathlib-leaner-bin-v1`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-mathlib-leaner-bin-v1/latest/readme) · [Kaggle Dataset](https://www.kaggle.com/datasets/michaelspletstoser/efm-mathlib-leaner-v01) · [Quickstart Notebook](https://www.kaggle.com/code/michaelspletstoser/efm-mathlib-leaner-v0-1-quickstart-explorer)
  - **EFM Chem-Theory v0.1 (`10` Pure Mathematical Theoretical Chemistry Proofs, `C01`–`C10`, `CBRN-Zero`, Lean 4 + Rust `efmc 0.3.2`):** [Harbor Hub (`icodeservice4u/efm-chem-theory-bin-v1`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-chem-theory-bin-v1/latest/readme) · [Kaggle Dataset](https://www.kaggle.com/datasets/michaelspletstoser/efm-chem-theory-v01) · [Quickstart Notebook](https://www.kaggle.com/code/michaelspletstoser/efm-chem-theory-v0-1-quickstart-explorer)
  - **Formal Math v0.3 (`20` Frontier Lean 4 Obligations, `P01`–`P20`, Rust `efmc 0.3.2`):** [Harbor Hub (`icodeservice4u/efm-formal-math-bin-v3`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-formal-math-bin-v3/latest/readme) · [Kaggle Dataset](https://www.kaggle.com/datasets/michaelspletstoser/efm-formal-math-v03) · [Quickstart Notebook](https://www.kaggle.com/code/michaelspletstoser/efm-formal-math-v0-3-quickstart-explorer)
  - **EFM-IR v0.1: Proof-Carrying Prose (`26` Zero-Judge Regulatory & Safety Audits, Rust `efm-ir` `<0.15 ms`, `0/364` shortcut bypasses):** [Harbor Hub (`icodeservice4u/efm-prose-audits-v1`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-prose-audits-v1/latest/readme) · [Kaggle Benchmark Leaderboard](https://www.kaggle.com/benchmarks/michaelspletstoser/efm-ir-v0-1-proof-carrying-prose) · [Kaggle Dataset (Usability 10.0)](https://www.kaggle.com/datasets/michaelspletstoser/efm-ir-v01-proof-carrying-prose)
  - **Enterprise & Science Records (`627` Tasks):** [Harbor Hub (`icodeservice4u/efm-records`)](https://hub.harborframework.com/datasets/icodeservice4u/efm-records) · [Kaggle Dataset (Usability 10.0)](https://www.kaggle.com/datasets/michaelspletstoser/efm-records) + zero-dep Rust verifier in [`verifiers/factory_core/`](./verifiers/factory_core/)
  - **Formal Math v0.1 (`45` Lean 4 Obligations, Rust `efmc 0.3.2`):** [Harbor Hub (`icodeservice4u/efm-formal-math-bin-v1`)](https://hub.harborframework.com/datasets/icodeservice4u/efm-formal-math-bin-v1) · [Kaggle Benchmark Leaderboard](https://www.kaggle.com/benchmarks/michaelspletstoser/efm-formal-math-v0-1) · [Kaggle Dataset (Usability 10.0)](https://www.kaggle.com/datasets/michaelspletstoser/efm-formal-math-v0-1-45-lean-4-obligations)
  - **Formal Math v0.2 (`20` Frontier Lean 4 Obligations, `S06`–`S07`, Rust `efmc 0.3.2`):** [Harbor Hub (`icodeservice4u/efm-formal-math-bin-v2`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-formal-math-bin-v2/latest/readme) · [Kaggle Benchmark Leaderboard](https://www.kaggle.com/benchmarks/michaelspletstoser/efm-formal-math-v0-2) · [Kaggle Dataset (Usability 10.0)](https://www.kaggle.com/datasets/michaelspletstoser/efm-formal-math-v0-2-20-frontier-lean-4-proofs)
  - **Cyber Protocol v0.1 (`23` Defensive Lean 4 Safety Proofs, Rust `efmc 0.3.2`):** [Harbor Hub (`icodeservice4u/efm-cyber-protocol-bin-v1`)](https://hub.harborframework.com/datasets/icodeservice4u/efm-cyber-protocol-bin-v1) · [Kaggle Benchmark Leaderboard](https://www.kaggle.com/benchmarks/michaelspletstoser/efm-cyber-protocol-v0-1) · [Kaggle Dataset (Usability 10.0)](https://www.kaggle.com/datasets/michaelspletstoser/efm-cyber-protocol-v0-1-23-lean-4-safety-proofs)
  - **Zero-Judge Engineering Audits (`BSP3-0101`, 3D+2D Nuclear Seismic Clearance):** [Harbor Hub (`icodeservice4u/efm-engineering-audits-v1`)](https://hub.harborframework.com/datasets/icodeservice4u/efm-engineering-audits-v1) · [Kaggle Benchmark Leaderboard](https://www.kaggle.com/benchmarks/michaelspletstoser/efm-zero-judge-engineering-audits) · [Kaggle Dataset (Usability 10.0)](https://www.kaggle.com/datasets/michaelspletstoser/bsp3-0101-nuclear-3d-2d-seismic-clearance)
- **Technical Reports:** [EFM-TR-01: Zero Gradient](./reports/01-zero-gradient-at-the-frontier.md) ([PDF](./reports/01-zero-gradient-at-the-frontier.pdf)) · [EFM-TR-02: 4K Schematics](./reports/02-no-planted-traps-4k-schematics.md) ([PDF](./reports/02-no-planted-traps-4k-schematics.pdf)) · [EFM-TR-03: Domains Are Dead](./reports/03-domains-are-dead-generalist-reasoning-stack.md) ([PDF](./reports/03-domains-are-dead-generalist-reasoning-stack.pdf)) · [EFM-TR-04: Project Laura](./reports/04-project-laura-vision-tower-lora-disentanglement.md) ([PDF](./reports/04-project-laura-vision-tower-lora-disentanglement.pdf)) · [EFM-TR-05: Single-GPU Formal Proof RLVR](./reports/05-single-gpu-formal-proof-rlvr.md) ([PDF](./reports/05-single-gpu-formal-proof-rlvr.pdf)) · [EFM-TR-06: Procedural Grading (PDF)](./reports/06-procedural-grading-study.pdf)
- **Position paper** — [Who Defines the Reward?](./reports/who-defines-the-reward.pdf) by Brian Kam (PDF, December 2026)
- **YouTube Technical Series:** [@english_for_machines](https://www.youtube.com/@english_for_machines) (35 deep-dive episodes + 50 Shorts)
- **Machine-Readable Catalog (for buyer agents):** [llms.txt](./llms.txt) | [catalog.json](./catalog.json)
- **MME Grader 0.3.2 Plain-English Guide (Dark Mode PDF):** [mme-grader-plain-english-guide.pdf](./reports/mme-grader-plain-english-guide.pdf) — how our compiled Rust 4K multimodal & engineering constraint verifier blocks shortcuts with zero LLM judges
- **Engineering Reference:** [ARCHITECTURE.md](./ARCHITECTURE.md)
- **Private 4K `Agentic-MME` Worlds, Lean-Verified `efmc` Design Tasks & Bespoke Lab Environments:** DM [@Machinegodx](https://x.com/Machinegodx) on X, open an issue on this repository, or submit an offer directly on any [DataVendor](https://datavendor.ai) listing

---

## Technical Reports

| ID | Title | Key Empirical Result | Read |
|---|---|---|---|
| **EFM-TR-01** | **Zero Gradient at the Frontier: Empirical Saturation of Multi-App Synthetic Company Benchmarks Across 9 Worlds** | `764` pre-audited Rust-graded tasks across `9` worlds → **`0.26%` (`2/764`)** frontier fail (`0/173` on 4-app Room 2s), while open-weight `DeepSeek V3.2` scales `62.9%` → `82.2%` (`V4 Pro`). | [Markdown](./reports/01-zero-gradient-at-the-frontier.md) · [PDF](./reports/01-zero-gradient-at-the-frontier.pdf) |
| **EFM-TR-02** | **No Planted Traps: Mapping Where Frontier Multimodal VLMs Still Fail on Deterministic 4K Engineering Schematics** | `43` frontier-screened schematic tasks across `6` engineering families (`0` planted verbal traps) → **`23.3%` (`10/43`)** `Gemini 4 Neon` fail tasks (`6× 0/2`, `89×` jump), T2 (`20.0%`) > T3 (`15.0%`) perceptual anomaly, and guarded partial credit unlocking `Qwen 3.6 Plus` (`0.0%` → `55.0%` on full `T1`). | [Markdown](./reports/02-no-planted-traps-4k-schematics.md) · [PDF](./reports/02-no-planted-traps-4k-schematics.pdf) |
| **EFM-TR-03** | **Domains Are Dead: Why Astrophysics, SaaS, Chemistry, and Finance Run on the Same Generalist Reasoning Stack** | `1,000` paired episodes (`500` tasks × `8` unrelated worlds, `0` domain FT): `DeepSeek V3.2 → V4 Pro` cuts errors uniformly (**Astrophysics `62.5%` ≈ Biocompute `61.5%` ≈ SaaS `61.4%` ≈ Lean 4 `58.6%`**, `ρ = 0.89`). `0/371` frontier-rung variance across 4 verticals vs. `0% → 100%` swing across 6 visual primitives inside 1 domain. | [Markdown](./reports/03-domains-are-dead-generalist-reasoning-stack.md) · [PDF](./reports/03-domains-are-dead-generalist-reasoning-stack.pdf) |
| **EFM-TR-04** | **Project Laura: Multi-Turn Blueprint Grounding, Deterministic Process Verification, and Cross-Engine Vision-Tower LoRA Disentanglement on Qwen2.5-VL-7B** | `3,492` deterministic Rust-verified tasks (`260` frozen eval + `150` DocVQA): `vLLM 0.35.0` without `--enable-tower-connector-lora` silently drops all `192` ViT MLP LoRA tensors; restoring unmerged tower LoRA (`Arm 4b`) passes `4/4` locked parity gates and adds **`+24.2 pp`** at `2W-Step90` (`51/260 → 114/260`, `+63/−0`, `p = 2.2 × 10⁻¹⁹`) and **`+17.6 pp`** pooled across all 6 checkpoints (`+66.7 pp` on Suite B piping), while holding `DocVQA-150` at `88.0%–90.0%`. | [Markdown](./reports/04-project-laura-vision-tower-lora-disentanglement.md) · [PDF](./reports/04-project-laura-vision-tower-lora-disentanglement.pdf) |
| **EFM-TR-05** | **Single-GPU Formal Proof RLVR: Verifier-Guided Online GRPO and Zero-Shot Constructive Transfer with Zero LLM Judges** *(Project Shannon)* | `1,400` deterministic episodes on `Qwen2.5-7B-Instruct` (single 24 GB L4, `20.58` compute units): held-out formal proofs **`0/80` → `54/80` SFT → `61/80` (`76.25%`, `+8.75pp`) Online GRPO** (`20/20` on 2 families), zero-shot unseen T4 witness transfer (`0/60` → `8/60` SFT / `7/60` GRPO), **`68/68` (`100%`) live Lean 4 `0-sorryAx`**, and `MATH-500` held above baseline (`102/150` → `103/150 = 68.7%`). | [Markdown](./reports/05-single-gpu-formal-proof-rlvr.md) · [PDF](./reports/05-single-gpu-formal-proof-rlvr.pdf) |
| **EFM-TR-06** | **Can LLM Graders Enforce Procedural Requirements? Deterministic Verification vs. Model Judgment Across 720 Multi-Turn Engineering Traces** *(Project Laura)* | On 120 traces with correct answers and a procedural violation, Qwen3-VL-8B-Instruct accepted 80 and Qwen3-VL-32B-Instruct accepted 117 under the shared rule. Gemini 3.8 Flash rejected all 114 it resolved and left six ungraded. The Rust verifier and Python reference agreed on all 720 traces. | [PDF](./reports/06-procedural-grading-study.pdf) |

---

## Environment & Trace Families

| Family | Scale & Verification | Highlights | Start Here (Free Sample) |
|---|---|---|---|
| **Zero-Luck Adversarial Text Games** | `100,500` procedural seeds (`Upstream`) + `10` kinematic tiers (`Park It`) | Exact minimax oracle, `66` shortcut bots blocked at `0.0%`, reference solver `500/500`, compiled Rust engine | [Upstream](https://datavendor.ai/listings/6928638f-dcce-4f4b-94ce-569fb6264d4e) / [Park It](https://datavendor.ai/listings/862872f3-d36a-4492-8b9b-0cf932c42fac) |
| **Formal Math v0.1 *(Open Source — Lean 4 + Rust `efmc 0.3.2`)*** | `45` Lean 4 obligations (`S01`–`S05`, Tiers 1–5; `45/45` cloud oracle `1.000`, `nop` `0.000`) | Cleanroom `.efm` proof language checks in `31 ms`, compiles zero-sorry to Lean 4 `v4.36.0`; retired from paid catalog and open-sourced | [Harbor Hub](https://hub.harborframework.com/datasets/icodeservice4u/efm-formal-math-bin-v1) · [Kaggle Benchmark](https://www.kaggle.com/benchmarks/michaelspletstoser/efm-formal-math-v0-1) · [Kaggle Dataset](https://www.kaggle.com/datasets/michaelspletstoser/efm-formal-math-v0-1-45-lean-4-obligations) |
| **Formal Math v0.2 *(Open Source — Frontier Lean 4 + Rust `efmc 0.3.2`)*** | `20` frontier obligations (`S06`–`S07`, Tiers 6–10 + historical pilot split; `20/20` cloud oracle `1.000`, `nop` `0.000`) | 5–6 var non-SOS Artin multipliers, Weyl-chamber quartics, and extremal `k=11`/`k=12` Sidon+sum-free witnesses (`0 sorryAx`, Lean 4 `v4.36.0`) | [Harbor Hub](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-formal-math-bin-v2/latest/readme) · [Kaggle Benchmark](https://www.kaggle.com/benchmarks/michaelspletstoser/efm-formal-math-v0-2) · [Kaggle Dataset](https://www.kaggle.com/datasets/michaelspletstoser/efm-formal-math-v0-2-20-frontier-lean-4-proofs) |
| **Formal Math v0.3 *(Open Source — Frontier Lean 4 + Rust `efmc 0.3.2`)*** | `20` next-gen frontier obligations (`P01`–`P20`; `20/20` cloud oracle `1.000`, `nop` `0.000`, `9/10` solo Gemini 4 Neon on `P11`–`P20`) | Multi-stage algebraic inequalities, non-SOS multiplier witnesses, and coupled invariant proofs (`0 sorryAx`, Lean 4 `v4.36.0`) | [Harbor Hub](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-formal-math-bin-v3/latest/readme) · [Kaggle Dataset](https://www.kaggle.com/datasets/michaelspletstoser/efm-formal-math-v03) |
| **Mathlib-Leaner v0.1 *(Open Source — Full Mathlib 4 + Leaner `0.7.0`)*** | `10` native Mathlib 4 proof tasks (`M01`–`M10`; `10/10` oracle, `0/10` nop, `10/10` solo Gemini 4 Neon) | Full Mathlib 4 kernel verification with anti-cheat guards blocking `sorry`, `debug.skipKernelTC`, metaprogramming, and signature shadowing | [Harbor Hub](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-mathlib-leaner-bin-v1/latest/readme) · [Kaggle Dataset](https://www.kaggle.com/datasets/michaelspletstoser/efm-mathlib-leaner-v01) |
| **Chem-Theory v0.1 *(Open Source — Mathematical Chemistry, `CBRN-Zero`)*** | `10` theoretical chemistry proofs (`C01`–`C10`; `10/10` oracle, `0/10` nop, `9/10` solo Gemini 4 Neon) | Pure symbolic CRNT mass-action Lyapunov stability, stoichiometry conservation cones, thermodynamics convexity, and Hückel molecular graph bounds (`0` wet-lab procedures) | [Harbor Hub](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-chem-theory-bin-v1/latest/readme) · [Kaggle Dataset](https://www.kaggle.com/datasets/michaelspletstoser/efm-chem-theory-v01) |
| **Cyber Protocol v0.1 *(Open Source — Defensive Lean 4 + Rust `efmc 0.3.2`)*** | `23` defensive protocol proofs (`104` Lean 4 sub-obligations across `S01`–`S03`; `23/23` cloud oracle `1.000`, `nop` `0.000`) | 100% defensive, refusal-free formal safety proofs across rate-limiters/DoS, BFT quorum slashing (incl. skew-transformed non-SOS sextics), IAM trust lattices, and anti-jamming MINLP schedules | [Harbor Hub](https://hub.harborframework.com/datasets/icodeservice4u/efm-cyber-protocol-bin-v1) · [Kaggle Benchmark](https://www.kaggle.com/benchmarks/michaelspletstoser/efm-cyber-protocol-v0-1) · [Kaggle Dataset](https://www.kaggle.com/datasets/michaelspletstoser/efm-cyber-protocol-v0-1-23-lean-4-safety-proofs) |
| **Zero-Judge 3D+2D Engineering Audits *(Open Source)*** | `BSP3-0101` nuclear auxiliary gallery 3D cutaway + 2D blueprint + deterministic `efm-ir-kernel` Rust proof verifier | `19`-model Kaggle leaderboard (`10/19` pass, `9/19` fail), `0` LLM judges, `0/350` exploit bypasses | [Kaggle Benchmark](https://www.kaggle.com/benchmarks/michaelspletstoser/efm-zero-judge-engineering-audits) · [Harbor Hub](https://hub.harborframework.com/datasets/icodeservice4u/efm-engineering-audits-v1) |
| **4K Multimodal VLM Tool Use** | Post-v9.5 Exclusive Frontier (`2` `0/2` Neon fails + free Neon-fail sample `MME_082`) | 4–5 sheet archival schematics, standalone compiled Rust grader (`mme-grader 0.1.0`, `--locked`, `0` LLM judges), calibrated Gemini 4 Neon & 3.8 Flash fails | [Frontier Pack (Free Neon-Fail Sample)](https://datavendor.ai/listings/9839fc60-29c7-43a2-9b0f-920457b6c147) |
| **Enterprise & Science Synthetic Companies *(Open Source)*** | `627` QA-certified tasks (`588` Golden + `39` Small/Mid/Frontier fails) across `9` invented companies | Up to `362` cross-linked files + `4` stateful simulated apps, compiled Rust grader (`factory_core`), `37.1%` open-weight headroom | [Harbor Hub (`icodeservice4u`)](https://hub.harborframework.com/datasets/icodeservice4u/efm-records) |
| **Verified MIT DeepSeek Agent Traces** | `700` code-verified passing SFT traces + `154` DPO pairs (`1,000` graded runs) | Strictly separate SKU from open-source tasks; 100% permissively licensed MIT DeepSeek provenance on zero-PII synthetic worlds | [All-Domains Traces](https://datavendor.ai/listings/416f5a24-a36f-4f40-83c4-f7c1505ae3d8) / [Cross-Domain Sampler](https://datavendor.ai/listings/fe9e3889-242b-4e97-945c-1337c37ff731) |

---

## Open-Source Benchmark on Harbor Hub (`627` Records Tasks)

All **627 QA-certified Enterprise & Science Records tasks** from [EFM-TR-01](./reports/01-zero-gradient-at-the-frontier.md) and [EFM-TR-03](./reports/03-domains-are-dead-generalist-reasoning-stack.md)—including every Golden difficulty ladder (`588` tasks) **and** every calibrated Small (`31`), Mid (`6`), and Frontier (`2`) fail—are open-sourced on **[Harbor Hub (`icodeservice4u`)](https://hub.harborframework.com/datasets/icodeservice4u/efm-records)**, and the full zero-dependency Rust verifier source (`factory_core`, `0` external crates) is right here in [`verifiers/factory_core/`](./verifiers/factory_core/).

| World | Domain | Golden | Small (Haiku Fail) | Mid (Sonnet Fail) | Frontier (Opus Fail) | Total |
|---|---|---:|---:|---:|---:|---:|
| **SaaS Firm** (*SaaS R1*) | Subscription SaaS | 90 | 2 | 1 | — | **93** |
| **Biocompute Lab** (*Biocomp R1*) | Bioinformatics | 73 | 5 | — | — | **78** |
| **Sky Lab** (*Astro R2*, 3 apps) | Astrophysics | 68 | 7 | 1 | — | **76** |
| **Chemistry Lab** (*Chem R2*, 4 apps) | Analytical Chemistry | 72 | 2 | — | — | **74** |
| **Assay Lab** (*Biotech R1*) | Biotech Wet Lab | 69 | 2 | — | — | **71** |
| **Water Lab** (*Chem R1*) | Water Testing Lab | 52 | 7 | 4 | 2 | **65** |
| **Accounting Firm** (*Fin R2*, 4 apps) | Accounting | 56 | 5 | — | — | **61** |
| **Security Firm** (*Cyber R1*) | Cybersecurity Ops | 56 | 1 | — | — | **57** |
| **Finance Firm** (*Finance R1*) | Corporate Finance | 52 | — | — | — | **52** |
| **All 9 Synthetic Worlds** | **7 Domains** | **588** | **31** | **6** | **2** | **627** |

---

## Live DataVendor Catalog (12 Paid Listings)

Every paid listing accepts offers on DataVendor and includes a **free sample containing the deterministic grader**. Exclusive packs are sold once and removed from every hosted platform within 30 days of sale. Task packs contain **0 model traces**; Agent Traces are sold separately with clean MIT open-weight provenance. *(Note: the legacy `.efm` v0.3.2 Formal Math listings were retired on 2026-12-12 and open-sourced on Harbor Hub + Kaggle Benchmarks.)*

### Exclusive Environments (Sold Once)

| Listing | Scope | List Price | Free Sample |
|---|---|---|---|
| **Upstream, Exclusive: Fault-Finding Game** | `100,500` seeds, adversarial minimax, `0/5` Sonnet 5.5, `3/5` Opus 5.5 | `$250,000` | [Try Sample](https://datavendor.ai/listings/6928638f-dcce-4f4b-94ce-569fb6264d4e) |
| **Park It, Exclusive: Kinematic Parking Game** | `2` tasks, `10` tiers, `10,500` seeds, `0/12` Haiku, `2/12` Sonnet, `7/12` Opus | `$150,000` | [Try Sample](https://datavendor.ai/listings/862872f3-d36a-4492-8b9b-0cf932c42fac) |

### Exclusive 4K Multimodal VLM Fail Packs (Sold Once, Zero Model Traces)

| Tier | Domain | Tasks | Measured Failure Calibration | List Price | Free Sample |
|---|---|---:|---|---:|---|
| **Frontier** | **VLM (4K)** | **2** | **Gemini 4 Neon `0/2` pass on `MME_083` & `MME_084` (`0/4` total; Rust grader, 8/8 HUD QA; free runnable Neon-fail sample `MME_082`)** | **`$40,000`** | [Try Neon-Fail Sample](https://datavendor.ai/listings/9839fc60-29c7-43a2-9b0f-920457b6c147) |

### Verified Agent Traces (MIT DeepSeek Provenance, For Offline SFT & DPO)

| Listing | Verified Passes | Graded Runs | DPO Pairs | List Price | Free Sample |
|---|---:|---:|---:|---:|---|
| **All-Domains Agent Traces Bundle (7 Domains)** | 661 | 920 | 137 | `$26,440` | [Try Sample](https://datavendor.ai/listings/416f5a24-a36f-4f40-83c4-f7c1505ae3d8) |
| SaaS Agent Traces | 119 | 180 | 29 | `$5,950` | [Try Sample](https://datavendor.ai/listings/10baa4e6-0bf9-4919-9eb5-9121553eb189) |
| Sky Lab Agent Traces | 114 | 136 | 18 | `$5,700` | [Try Sample](https://datavendor.ai/listings/451b5124-d2c0-46a3-9570-8cd159158a75) |
| Assay Lab Agent Traces | 111 | 138 | 17 | `$5,550` | [Try Sample](https://datavendor.ai/listings/f42459a6-fb17-4b7e-8f53-7451f6bbf29c) |
| Biocompute Lab Agent Traces | 110 | 146 | 24 | `$5,500` | [Try Sample](https://datavendor.ai/listings/d01f4c4c-108b-4b75-a59a-e313a81d5cd8) |
| Water Lab Agent Traces | 76 | 104 | 14 | `$3,800` | [Try Sample](https://datavendor.ai/listings/db75be61-4778-4c62-b45f-6293a9f54bd9) |
| Cross-Domain Agent Traces Sampler | 70 | 124 | 54 | `$3,500` | [Try Sample](https://datavendor.ai/listings/fe9e3889-242b-4e97-945c-1337c37ff731) |
| Security Firm Agent Traces | 70 | 112 | 18 | `$3,500` | [Try Sample](https://datavendor.ai/listings/b537d19d-3783-47af-92d0-8f6b98f2f989) |
| Finance Firm Agent Traces | 61 | 104 | 17 | `$3,050` | [Try Sample](https://datavendor.ai/listings/cedb2035-d7a9-435b-bd24-b97672727748) |

---

## YouTube Engineering Deep-Dive Series

Watch the complete playlists (**35 deep-dive episodes + 50 Shorts**, newest first): **[RLVR and Verifiable RL Environments](https://www.youtube.com/playlist?list=PLNqOe9ya2ie8)** · **[Engineering Verifiable RL Worlds & Graders](https://www.youtube.com/playlist?list=PLMntZPKNixsA)** · **[60-Second Shorts](https://www.youtube.com/playlist?list=PLGqIdEQhVT1Y)**

| EP | Episode | Core Topic |
|---:|---|---|
| 46 | [Anthropic Rattle vs EFM: Why Production Provers Are Not RLVR Languages](https://www.youtube.com/watch?v=uO_3OgnUieU) | Production systems provers (`Rattle` / `AnTT`) vs adversarial RLVR languages (`efmc` + `EFM-IR`, `<0.15 ms`, `0/364` bypasses) |
| 45 | [The 10x Bull Case vs 5 Year Bear Case for AI RL Tasks](https://www.youtube.com/watch?v=UrHQgDMmHCk) | External RL environment supply, `0.30` pass-rate rule, and why operator-led Datasmith labs beat 200-contractor rubric factories |
| 41 | [Making an LLM Judge 4x Bigger Made It Pass 97 Percent of Cheaters](https://www.youtube.com/watch?v=ZRoV9EtUtVE) | `EFM-TR-06`: scaling an open-weight judge from `8B` to `32B` pushed procedural false acceptance from `66.7%` to `97.5%` across `720` traces |
| 40 | [Why Half of Frontier AI Benchmark Fails Are Fake](https://www.youtube.com/watch?v=C6fhG7qFnY8) | Forensic trace audits: compiler false negatives, external API stalls, and why unverified leaderboard fail rates mislead |
| 39 | [Domains Are Dead. Why Astrophysics and SaaS Run on the Same AI Stack](https://www.youtube.com/watch?v=gllZzkocFw0) | `EFM-TR-03`: `1,000` paired DeepSeek episodes across `8` worlds (`ρ = 0.89`) proving generalist reasoning beats vertical silos |
| 38 | [What English for Machines Builds for AI Post-Training Labs](https://www.youtube.com/watch?v=QLEVz5mmPLg) | Full lab overview: deterministic Rust & Lean 4 verifiers, `4K` engineering schematics, formal proof ladders, and open Harbor suites |
| 37 | [Why RL Gradient Is Everything in AI Post-Training](https://www.youtube.com/watch?v=zAbrh8Yw8z4) | Group-based RLVR math: why `100%`-pass and `0%`-pass tasks yield zero gradient and how calibrated difficulty bands drive uplift |
| 35 | [A2A Data Platforms Like DataVendor. How AI Agents Buy Training Data](https://www.youtube.com/watch?v=nIyhKJVIYic) | Machine-readable catalogs (`llms.txt`, `catalog.json`), runnable free samples, and deterministic local evaluation before purchase |
| 34 | [Turning Unverifiable AI Domains Into Verifiable RLVR Outcomes](https://www.youtube.com/watch?v=4qm6JRZTVs0) | Moving finance, legal, compliance, and operations off LLM rubrics into deterministic compiled invariants and proof-carrying prose |
| 33 | [RLVR for Physical AI. How Robots Train Without Reward Hacking](https://www.youtube.com/watch?v=BsKi_vzNCug) | Verifiable kinematic and physical invariants for robotics control without brittle heuristic reward shaping |
| 32 | [How to Create an RLVR Environment From Scratch. 6 Step Blueprint](https://www.youtube.com/watch?v=Ib29ycjIFgY) | End-to-end engineering playbook: clean-room synthesis, SHA-256 spec locks, shortcut-bot red-teaming, and oracle/nop certification |
| 31 | [The Eval Awareness Paradox. Why Stealth AI Benchmarks Are Doomed](https://www.youtube.com/watch?v=it-VYiwvXwk) | Why hiding evaluations from frontier agents fails and why verifiable, ungameable task mechanics beat stealth |
| 30 | [Why False Negatives Kill Frontier RL Faster Than Reward Hacking](https://www.youtube.com/watch?v=zqp2_UT41C8) | How broken verifiers punish valid solutions during RLVR rollouts and collapse exploration |
| 29 | [Instruments for Science. Prose for Machine Minds](https://www.youtube.com/watch?v=8Dd5obGb2jM) | Calibrated scientific instrumentation as the blueprint for deterministic machine-checkable specifications |
| 28 | [Slop Experts. Why 15 Years of Credentials Still Trains AI Slop](https://www.youtube.com/watch?v=SugXTKGvUGA) | Why domain credentials without deterministic verification still produce noisy rubrics and broken training signals |
| 27 | [AI Just Beat the Compiler by 33% and Proved It Has Zero Bugs](https://www.youtube.com/watch?v=cdrKSuexOiU) | Machine-checked superoptimization: pairing AI search with formal equivalence verification |
| 26 | [The Synthetic Data Gold Rush. Why Most of It Is Fool's Gold](https://www.youtube.com/watch?v=pTprDsp5hvE) | Clean-room procedural synthesis vs teacher-model distillation and unverifiable synthetic text |
| 24 | [8 Days From Blank Repo to Cracking Gemini 4 Neon (Lab Log)](https://www.youtube.com/watch?v=Li32gh6DwlQ) | `EFM-TR-02`: 4K multimodal cutaway schematics, curved backplane harnesses, and live frontier failure discovery |
| 22 | [After the Post-Quantum AI Scare. 750x Faster Proofs for Security](https://www.youtube.com/watch?v=yvawel13hHI) | Defensive protocol verification, fast Rust proof checking, and zero-sorry Lean 4 lowering for security |
| 19 | [CI Engineering in the Agent Era. Become a Verifier Engineer](https://www.youtube.com/watch?v=zzZF7gKHXzA) | Deterministic CI gates, compiled Rust verifiers, and zero-judge invariants for autonomous coding agents |
| 16 | [Why Big RL Platforms Lose on Quality to Operator-Led Labs](https://www.youtube.com/watch?v=iNWSdQirakQ) | Small high-skill engineering loops vs multi-layer contractor playbooks in rapidly shifting frontier evals |
| 15 | [From MTurk Clicks to Code-Graded RL Worlds. 4 Eras of AI Data](https://www.youtube.com/watch?v=_-mq-6BWyRQ) | Evolution from crowd labeling and RLHF preference pairs to compiled zero-judge RLVR environments |
| 14 | [The 5 Levels of AI Operation. From Chat to Harness Harnesses](https://www.youtube.com/watch?v=QDT8rhCZths) | Moving from single-turn chat to autonomous multi-agent orchestration with deterministic verification gates |
| 13 | [The Agentic Procurement Economy. Building Products for Agents](https://www.youtube.com/watch?v=ABno49jY_pY) | `llms.txt`, runnable free samples, deterministic local eval, and agent-to-agent distribution |
| 12 | [The Rare Skill Combo Behind World-Class RL Environments](https://www.youtube.com/watch?v=2XlqjHTC_Dg) | Systems + eval + daily operation; why expert operators lead the frontier |
| 11 | [LLM Judges vs Code Verifiers. Why Rust Beats Python for RLVR](https://www.youtube.com/watch?v=pgPNGWpR_14) | Sycophancy hacking vs zero-dependency compiled Rust verifiers |
| 10 | [Agent Traces vs RL Tasks. Why They Are Two Separate Products](https://www.youtube.com/watch?v=pcaOYMsaXO8) | Anti-distillation ToS, MIT DeepSeek provenance, SFT/DPO vs online RLVR |
| 09 | [Why General Reasoning Beats Narrow Domain Training](https://www.youtube.com/watch?v=N7-0No3wQyc) | Cross-domain lift across invented worlds with `0` domain fine-tuning |
| 08 | [Why Verifiable RL Environments Are the Next Business Moat](https://www.youtube.com/watch?v=i73BrAH6Aas) | Scale packs vs exclusive procedural generators across labs and vertical buyers |
| 07 | [Why Frontier Agents Are Saturating Enterprise Records Tasks](https://www.youtube.com/watch?v=LPHTDDfXf-M) | `EFM-TR-01`: enterprise records saturation (`0.26%` frontier fail) and shift to games, schematics, and formal math |
| 06 | [Turning AI Reward Hacking Into Mathematical Discovery](https://www.youtube.com/watch?v=BN6aFv7B3r4) | Cryptographic spec locks, theorem ladders, `27.5%` (V3.2) vs `70.0%` (V4 Pro) scaling |
| 05 | [Small Frontier vs Big Open-Weight VLMs on 4K Agent Tasks](https://www.youtube.com/watch?v=NnxlQ2L-6As) | `83.3%` open-weight VLM headroom, `4`-way head-to-head, multiplicative anti-cheat |
| 04 | [Building Zero-Luck Text Games for RLVR Training](https://www.youtube.com/watch?v=V0fAcZZ7ZZc) | `Upstream` (`100,500` seeds, adversarial minimax, `66` bots `0%`) & `Park It` |
| 03 | [How Autonomous AI Companies Build Code-Graded RL Environments](https://www.youtube.com/watch?v=cbCZ7AsPELQ) | 5-role synthetic fiscal years, frozen snapshots, Rust grading, Rule P6 |
| 02 | [Building a Proof Language 750 Times Faster Than a Kernel](https://www.youtube.com/watch?v=gvAT3q9FneA) | Cleanroom Rust proof checker (`31 ms` vs `23.8 s`), Lean 4 lowering, hint surface |

---

## Team

- **Michael (`ICodeService4u`)** — Founder & Principal Research Engineer
- **Brian (`brian1001-work`)** — Lead Research Engineer *(multimodal VLM frontier tasks, formal math `efmc` / Lean 4 discovery ladders, and kinematic game environments)*

---

## Direct & Custom Lab Inquiries

For **private 4K `Agentic-MME` multimodal worlds**, **Lean-verified `efmc` design tasks**, **bespoke deterministic RLVR environments**, or multi-domain licensing:
- **X (DMs open):** [@Machinegodx](https://x.com/Machinegodx)
- **Self-Serve Offers & Free Samples:** [DataVendor](https://datavendor.ai) (every listing accepts offers directly)
- **GitHub Issues:** Open an issue in [ICodeService4u/english-for-machines](https://github.com/ICodeService4u/english-for-machines/issues)

---

## Disclaimer & Provenance

Everything in our synthetic worlds is invented: companies, people, clients, vendors, lab records, filings, exhibits, and figures contain **zero real PII, real company data, or third-party proprietary task content**. English for Machines is an independent seller listing environments and traces on DataVendor.
