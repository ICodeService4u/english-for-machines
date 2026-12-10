# English for Machines

> *telescopes for astronomy*  
> *microscopes for biology*  
> *code for computers*  
> *prose for machine minds*  
>
> — English for Machines

**Code-graded RL environments and verified agent traces for reinforcement learning with verifiable rewards (RLVR), offline SFT/DPO, and deterministic AI agent evaluation.**

Every environment ships as a Docker-packaged MCP runtime with a deterministic code verifier (**standalone compiled Rust** or **Lean 4 formal kernel**, with **0 LLM judges**) and a **runnable free sample** on [DataVendor](https://datavendor.ai) so teams can run the grader locally before buying.

- **Technical Reports:** [EFM-TR-01: Zero Gradient](./reports/01-zero-gradient-at-the-frontier.md) ([PDF](./reports/01-zero-gradient-at-the-frontier.pdf)) · [EFM-TR-02: 4K Schematics](./reports/02-no-planted-traps-4k-schematics.md) ([PDF](./reports/02-no-planted-traps-4k-schematics.pdf)) · [EFM-TR-03: Domains Are Dead](./reports/03-domains-are-dead-generalist-reasoning-stack.md) ([PDF](./reports/03-domains-are-dead-generalist-reasoning-stack.pdf)) · [EFM-TR-05: Single-GPU Formal Proof RLVR](./reports/05-single-gpu-formal-proof-rlvr.md) ([PDF](./reports/05-single-gpu-formal-proof-rlvr.pdf))
- **YouTube Technical Series:** [@english_for_machines](https://www.youtube.com/@english_for_machines) (14 deep-dive episodes + 24 Shorts)
- **Machine-Readable Catalog (for buyer agents):** [llms.txt](./llms.txt) | [catalog.json](./catalog.json)
- **Engineering Reference:** [ARCHITECTURE.md](./ARCHITECTURE.md)
- **Direct / Custom Lab Inquiries:** DM [@Machinegodx](https://x.com/Machinegodx) on X, open an issue on this repository, or submit an offer directly on any [DataVendor](https://datavendor.ai) listing

---

## Technical Reports

| ID | Title | Key Empirical Result | Read |
|---|---|---|---|
| **EFM-TR-01** | **Zero Gradient at the Frontier: Empirical Saturation of Multi-App Synthetic Company Benchmarks Across 9 Worlds** | `764` pre-audited Rust-graded tasks across `9` worlds → **`0.26%` (`2/764`)** frontier fail (`0/173` on 4-app Room 2s), while open-weight `DeepSeek V3.2` scales `62.9%` → `82.2%` (`V4 Pro`). | [Markdown](./reports/01-zero-gradient-at-the-frontier.md) · [PDF](./reports/01-zero-gradient-at-the-frontier.pdf) |
| **EFM-TR-02** | **No Planted Traps: Mapping Where Frontier Multimodal VLMs Still Fail on Deterministic 4K Engineering Schematics** | `43` frontier-screened schematic tasks across `6` engineering families (`0` planted verbal traps) → **`23.3%` (`10/43`)** `Gemini 4 Neon` fail tasks (`6× 0/2`, `89×` jump), T2 (`20.0%`) > T3 (`15.0%`) perceptual anomaly, and guarded partial credit unlocking `Qwen 3.6 Plus` (`0.0%` → `55.0%` on full `T1`). | [Markdown](./reports/02-no-planted-traps-4k-schematics.md) · [PDF](./reports/02-no-planted-traps-4k-schematics.pdf) |
| **EFM-TR-03** | **Domains Are Dead: Why Astrophysics, SaaS, Chemistry, and Finance Run on the Same Generalist Reasoning Stack** | `1,000` paired episodes (`500` tasks × `8` unrelated worlds, `0` domain FT): `DeepSeek V3.2 → V4 Pro` cuts errors uniformly (**Astrophysics `62.6%` ≈ Biocompute `61.5%` ≈ SaaS `61.3%` ≈ Lean 4 `58.6%`**, `ρ = 0.96`). `0/371` frontier variance across 4 verticals vs. `0% → 100%` swing across 6 visual primitives inside 1 domain. | [Markdown](./reports/03-domains-are-dead-generalist-reasoning-stack.md) · [PDF](./reports/03-domains-are-dead-generalist-reasoning-stack.pdf) |
| **EFM-TR-04** | **Project Laura: Clean-Room 4K Blueprint VLM SFT → Online Multi-Turn GRPO** *(in progress)* | Clean-room monochrome engineering blueprint post-training & zero-shot OOD transfer on `Qwen2.5-VL-7B-Instruct` with compiled Rust `mme-grader`. | *Running now* |
| **EFM-TR-05** | **Single-GPU Formal Proof RLVR: Verifier-Guided Online GRPO and Zero-Shot Constructive Transfer with Zero LLM Judges** *(Project Shannon)* | `1,400` deterministic episodes on `Qwen2.5-7B-Instruct` (single 24 GB L4, `20.58` compute units): held-out formal proofs **`0/80` → `54/80` SFT → `61/80` (`76.25%`, `+8.75pp`) Online GRPO** (`20/20` on 2 families), zero-shot unseen T4 witness transfer (`0/60` → `8/60` SFT / `7/60` GRPO), **`68/68` (`100%`) live Lean 4 `0-sorryAx`**, and `MATH-500` held above baseline (`102/150` → `103/150 = 68.7%`). | [Markdown](./reports/05-single-gpu-formal-proof-rlvr.md) · [PDF](./reports/05-single-gpu-formal-proof-rlvr.pdf) |

---

## Environment & Trace Families

| Family | Scale & Verification | Highlights | Start Here (Free Sample) |
|---|---|---|---|
| **Zero-Luck Adversarial Text Games** | `100,500` procedural seeds (`Upstream`) + `10` kinematic tiers (`Park It`) | Exact minimax oracle, `66` shortcut bots blocked at `0.0%`, reference solver `500/500`, compiled Rust engine | [Upstream](https://datavendor.ai/listings/6928638f-dcce-4f4b-94ce-569fb6264d4e) / [Park It](https://datavendor.ai/listings/862872f3-d36a-4492-8b9b-0cf932c42fac) |
| **Formal Math (Lean 4 + Rust Checker)** | `40` Golden Lean 4 obligations + `39` verified proof traces (`17` DPO pairs) | Cleanroom proof language checks 6-proof suite in `31 ms` vs `23.8 s` (`750x` faster), compiles zero-sorry to Lean 4 | [Formal Math Pack](https://datavendor.ai/listings/1f95a11a-b083-4179-b4e3-b73a1d2942be) / [Math Traces](https://datavendor.ai/listings/aed1e6cd-1906-45dd-bd47-68e8657e8aaa) |
| **4K Multimodal VLM Tool Use** | Post-v9.5 Exclusive Frontier (`2` `0/2` Neon fails + free Neon-fail sample `MME_082`) & Mid (`3` `0/2` Flash fails + free `MME_077` sample) | 4–5 sheet archival schematics, standalone compiled Rust grader (`mme-grader 0.1.0`, `--locked`, `0` LLM judges), calibrated Gemini 4 Neon & 3.8 Flash fails | [Frontier Pack (Free Neon-Fail Sample)](https://datavendor.ai/listings/9839fc60-29c7-43a2-9b0f-920457b6c147) / [Mid Pack (Flash Fails)](https://datavendor.ai/listings/d42569e8-771a-4558-a23e-faff9f7c384b) |
| **Enterprise & Science Synthetic Companies** | `588` Golden tasks across `9` invented companies + Exclusive Frontier/Mid/Small packs | Up to `362` cross-linked files + `4` stateful simulated apps, compiled Rust grader (`factory_core`), `37.1%` open-weight headroom | [Enterprise Bundle (45 samples)](https://datavendor.ai/listings/afcd023f-beef-483e-b788-2a51b7478da5) · [Chemistry Lab](https://datavendor.ai/listings/eee858f2-427d-4d91-aa78-9f249e864970) · [Accounting Firm](https://datavendor.ai/listings/ee074da7-6d59-4c03-bfbb-920ff80df1fb) |
| **Verified MIT DeepSeek Agent Traces** | `700` code-verified passing SFT traces + `154` DPO pairs (`1,000` graded runs) | Strictly separate SKU from Task Packs; 100% permissively licensed MIT DeepSeek provenance on zero-PII synthetic worlds | [All-Domains Traces](https://datavendor.ai/listings/416f5a24-a36f-4f40-83c4-f7c1505ae3d8) / [Cross-Domain Sampler](https://datavendor.ai/listings/fe9e3889-242b-4e97-945c-1337c37ff731) |

---

## Live DataVendor Catalog (46 Listings)

Every listing accepts offers on DataVendor and includes a **free sample containing the deterministic grader**. Exclusive packs are sold once and removed from every hosted platform within 30 days of sale. Task packs contain **0 model traces**; Agent Traces are sold separately with clean MIT open-weight provenance.

### Exclusive Environments (Sold Once)

| Listing | Scope | List Price | Free Sample |
|---|---|---|---|
| **Upstream, Exclusive: Fault-Finding Game** | `100,500` seeds, adversarial minimax, `0/5` Sonnet 5.5, `3/5` Opus 5.5 | `$250,000` | [Try Sample](https://datavendor.ai/listings/6928638f-dcce-4f4b-94ce-569fb6264d4e) |
| **Park It, Exclusive: Kinematic Parking Game** | `2` tasks, `10` tiers, `10,500` seeds, `0/12` Haiku, `2/12` Sonnet, `7/12` Opus | `$150,000` | [Try Sample](https://datavendor.ai/listings/862872f3-d36a-4492-8b9b-0cf932c42fac) |

### Exclusive Fail Packs (Sold Once, Zero Model Traces)

| Tier | Domain | Tasks | Measured Failure Calibration | List Price | Free Sample |
|---|---|---:|---|---:|---|
| **Frontier** | **VLM (4K)** | **2** | **Gemini 4 Neon `0/2` pass on `MME_083` & `MME_084` (`0/4` total; Rust grader, 8/8 HUD QA; free runnable Neon-fail sample `MME_082`)** | **`$40,000`** | [Try Neon-Fail Sample](https://datavendor.ai/listings/9839fc60-29c7-43a2-9b0f-920457b6c147) |
| Frontier | Water Lab | 2 | Claude Opus 5.5 `0/2` pass on both tasks (`0/4` total) | `$20,000` | [Try Sample](https://datavendor.ai/listings/b40ca406-bed0-482e-bd40-eb0153d74cda) |
| **Mid** | **VLM (4K)** | **3** | **Gemini 3.8 Flash `0/2` pass on all 3; Gemini 4 Neon passes all (Rust grader, 8/8 HUD QA)** | **`$15,000`** | [Try Sample](https://datavendor.ai/listings/d42569e8-771a-4558-a23e-faff9f7c384b) |
| Mid | Water Lab | 4 | Failed by Claude Sonnet 5.5; Opus 5.5 passes | `$20,000` | [Try Sample](https://datavendor.ai/listings/cb64ae17-3810-42bf-bb9d-8cb5a69c8ede) |
| Mid | Sky Lab | 1 | Claude Sonnet 5.5 `0/2` pass; Opus 5.5 passes | `$5,000` | [Try Sample](https://datavendor.ai/listings/78fabf90-3fe1-4a48-8744-8c6bf468c121) |
| Mid | SaaS | 1 | Failed by Claude Sonnet 5.5; Opus 5.5 passes | `$5,000` | [Try Sample](https://datavendor.ai/listings/81ed012d-27f0-48e1-9bd1-e59c373d0e01) |
| Small | Sky Lab | 7 | Failed by Claude Haiku 5.5; Sonnet 5.5 passes | `$14,000` | [Try Sample](https://datavendor.ai/listings/49d5773b-ec38-4c07-983b-cfba6a916044) |
| Small | Water Lab | 7 | Failed by Claude Haiku 5.5; Sonnet 5.5 passes | `$14,000` | [Try Sample](https://datavendor.ai/listings/2cdeb123-292f-406b-80a2-570a379a6386) |
| Small | Biocompute | 5 | Failed by Claude Haiku 5.5; Sonnet 5.5 passes | `$10,000` | [Try Sample](https://datavendor.ai/listings/bbd61e2c-f2e8-423e-951a-c656e5261177) |
| Small | Accounting Firm | 5 | Claude Haiku 5.5 `0/2` pass on 2 tasks, `1/2` pass on 3 tasks; Gemini 3.8 Flash `5/5` pass | `$10,000` | [Try Sample](https://datavendor.ai/listings/4158bda5-5659-434d-9ff9-634beef0f6e7) |
| Small | Chemistry Lab | 2 | Failed by Claude Haiku 5.5 (`6/6` HUD QA pass); Gemini 3.8 Flash passes | `$4,000` | [Try Sample](https://datavendor.ai/listings/a1f0f719-929c-4798-ac87-2a5b71d7ee48) |
| Small | SaaS | 2 | Failed by Claude Haiku 5.5; Sonnet 5.5 passes | `$4,000` | [Try Sample](https://datavendor.ai/listings/3cb918f8-a770-4149-b68b-47f6ae3d7a3a) |
| Small | Assay Lab | 2 | Failed by Claude Haiku 5.5; Sonnet 5.5 passes | `$4,000` | [Try Sample](https://datavendor.ai/listings/d4e94cc4-ebaf-416b-8cb2-cb9b5ebc9bc3) |
| Small | Security Firm | 1 | Failed by Claude Haiku 5.5; Sonnet 5.5 passes | `$2,000` | [Try Sample](https://datavendor.ai/listings/43578c53-9dfa-4309-b56c-4be053f099cc) |

### Non-Exclusive Golden Task Packs & Samplers (For Online RLVR & Evals)

| Listing | Tasks | List Price | Free Sample |
|---|---:|---:|---|
| Enterprise & Science Golden Bundle (9 Worlds) | 588 | `$470,400` | [Try Sample (45 tasks)](https://datavendor.ai/listings/afcd023f-beef-483e-b788-2a51b7478da5) |
| SaaS Golden Task Pack / 10-Task Sampler | 90 / 10 | `$90,000` / `$10,000` | [Full](https://datavendor.ai/listings/5dbdc3c1-41b3-4799-874f-5b3b56185c6f) · [Sampler](https://datavendor.ai/listings/96d639e7-fb2f-47d7-ac01-fca763edd73b) |
| Biocompute Lab Golden Task Pack / 10-Task Sampler | 73 / 10 | `$73,000` / `$10,000` | [Full](https://datavendor.ai/listings/eedfb7d6-84df-448a-a4fc-f1187f090806) · [Sampler](https://datavendor.ai/listings/5eec8080-8a2f-44c1-b2b8-33edaff979c9) |
| Chemistry Lab Golden Task Pack / 10-Task Sampler | 72 / 10 | `$72,000` / `$10,000` | [Full](https://datavendor.ai/listings/eee858f2-427d-4d91-aa78-9f249e864970) · [Sampler](https://datavendor.ai/listings/c757a2e8-1930-4ff4-8fbd-3d72809f2253) |
| Assay Lab Golden Task Pack / 10-Task Sampler | 69 / 10 | `$69,000` / `$10,000` | [Full](https://datavendor.ai/listings/da420fd7-69ec-46c9-a713-1b8047457b0c) · [Sampler](https://datavendor.ai/listings/111c96c9-c040-4559-9d13-7ff283df0dd3) |
| Sky Lab Golden Task Pack / 10-Task Sampler | 68 / 10 | `$68,000` / `$10,000` | [Full](https://datavendor.ai/listings/7f487241-e869-4d3f-af3e-328f9569addd) · [Sampler](https://datavendor.ai/listings/d478bd21-4826-4b05-adb1-1c571f0bc22a) |
| Accounting Firm Golden Task Pack / 10-Task Sampler | 56 / 10 | `$56,000` / `$10,000` | [Full](https://datavendor.ai/listings/ee074da7-6d59-4c03-bfbb-920ff80df1fb) · [Sampler](https://datavendor.ai/listings/77f8c4df-9e99-45b7-9ecb-7971953161a4) |
| Security Firm Golden Task Pack / 10-Task Sampler | 56 / 10 | `$56,000` / `$10,000` | [Full](https://datavendor.ai/listings/0724e86a-80e8-43b8-97d7-03c9dd55a808) · [Sampler](https://datavendor.ai/listings/5fff0c92-82c5-43a9-86f4-35274d004ce4) |
| Water Lab Golden Task Pack / 10-Task Sampler | 52 / 10 | `$52,000` / `$10,000` | [Full](https://datavendor.ai/listings/ee997aa7-7e7d-4dec-96c3-10a6891ce200) · [Sampler](https://datavendor.ai/listings/62270f9b-879e-4472-8acd-16f91ef385be) |
| Finance Firm Golden Task Pack / 10-Task Sampler | 52 / 10 | `$52,000` / `$10,000` | [Full](https://datavendor.ai/listings/b87d6cb5-f9bf-480f-b965-cf7a01b5698b) · [Sampler](https://datavendor.ai/listings/dcdfc11a-8f89-416b-890c-a2803542794f) |
| Formal Math Golden Task Pack (Lean 4) | 40 | `$40,000` | [Try Sample](https://datavendor.ai/listings/1f95a11a-b083-4179-b4e3-b73a1d2942be) |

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
| **Formal Math Agent Traces (Lean 4)** | 39 | 80 | 17 | `$1,950` | [Try Sample](https://datavendor.ai/listings/aed1e6cd-1906-45dd-bd47-68e8657e8aaa) |

---

## YouTube Engineering Deep-Dive Series

Watch the complete playlist: **[RLVR and Verifiable RL Environments](https://www.youtube.com/playlist?list=PLNqOe9ya2ie8)** · **[Engineering Verifiable RL Worlds & Graders](https://www.youtube.com/playlist?list=PLMntZPKNixsA)** · **[60-Second Shorts](https://www.youtube.com/playlist?list=PLGqIdEQhVT1Y)**

| # | Episode | Core Topic |
|---:|---|---|
| 01 | [How Autonomous AI Companies Build Code-Graded RL Environments](https://www.youtube.com/watch?v=cbCZ7AsPELQ) | 5-role synthetic fiscal years, frozen snapshots, Rust grading, Rule P6 |
| 02 | [Building a Proof Language 750 Times Faster Than a Kernel](https://www.youtube.com/watch?v=gvAT3q9FneA) | Cleanroom Rust proof checker (`31 ms` vs `23.8 s`), Lean 4 lowering, hint surface |
| 03 | [Building Zero-Luck Text Games for RLVR Training](https://www.youtube.com/watch?v=V0fAcZZ7ZZc) | `Upstream` (`100,500` seeds, adversarial minimax, `66` bots `0%`) & `Park It` |
| 04 | [Small Frontier vs Big Open-Weight VLMs on 4K Agent Tasks](https://www.youtube.com/watch?v=NnxlQ2L-6As) | `83.3%` open-weight VLM headroom, `4`-way head-to-head, multiplicative anti-cheat |
| 05 | [Turning AI Reward Hacking Into Mathematical Discovery](https://www.youtube.com/watch?v=BN6aFv7B3r4) | Cryptographic spec locks, theorem ladders, `27.5%` (V3.2) vs `70.0%` (V4 Pro) scaling |
| 06 | [Why Frontier Agents Are Saturating Enterprise Records Tasks](https://www.youtube.com/watch?v=LPHTDDfXf-M) | `492`-task funnel (`2` frontier fails = `0.41%`), shift to games & formal math |
| 07 | [Why Verifiable RL Environments Are the Next Business Moat](https://www.youtube.com/watch?v=i73BrAH6Aas) | `10` labs to `100,000` vertical buyers, scale packs vs exclusive generators |
| 08 | [Why General Reasoning Beats Narrow Domain Training](https://www.youtube.com/watch?v=N7-0No3wQyc) | Cross-domain lift across `10` invented worlds with `0` domain fine-tuning |
| 09 | [Agent Traces vs RL Tasks. Why They Are Two Separate Products](https://www.youtube.com/watch?v=pcaOYMsaXO8) | Anti-distillation ToS, MIT DeepSeek provenance, SFT/DPO vs online RLVR |
| 10 | [LLM Judges vs Code Verifiers. Why Rust Beats Python for RLVR](https://www.youtube.com/watch?v=pgPNGWpR_14) | Sycophancy hacking vs zero-dependency compiled Rust verifiers |
| 11 | [The Rare Skill Combo Behind World-Class RL Environments](https://www.youtube.com/watch?v=2XlqjHTC_Dg) | Systems + eval + daily operation; why expert operators lead the frontier |
| 12 | [The Agentic Procurement Economy. Building Products for Agents](https://www.youtube.com/watch?v=ABno49jY_pY) | `llms.txt`, runnable free samples, deterministic local eval, agent-to-agent distribution |
| 13 | [CI Engineering in the Agent Era. Become a Verifier Engineer](https://www.youtube.com/watch?v=zzZF7gKHXzA) | Deterministic CI gates, compiled Rust verifiers, zero-judge invariants for coding agents |
| 14 | [8 Days From Blank Repo to Cracking Gemini 4 Neon (Lab Log)](https://www.youtube.com/watch?v=Li32gh6DwlQ) | 4K multimodal cutaway schematics, curved backplane harnesses, live Gemini 4 Neon failure discovery |

---

## Team

- **Michael (`ICodeService4u`)** — Founder & Principal Research Engineer
- **Brian (`brian1001-work`)** — Lead Research Engineer *(multimodal VLM frontier tasks, formal math `efmc` / Lean 4 discovery ladders, and kinematic game environments)*

---

## Direct & Custom Lab Inquiries

For exclusive fail packs, custom deterministic RLVR worlds, or multi-domain bundle licensing:
- **X (DMs open):** [@Machinegodx](https://x.com/Machinegodx)
- **Self-Serve Offers & Free Samples:** [DataVendor](https://datavendor.ai) (every listing accepts offers directly)
- **GitHub Issues:** Open an issue in [ICodeService4u/english-for-machines](https://github.com/ICodeService4u/english-for-machines/issues)

---

## Disclaimer & Provenance

Everything in our synthetic worlds is invented: companies, people, clients, vendors, lab records, filings, exhibits, and figures contain **zero real PII, real company data, or third-party proprietary task content**. English for Machines is an independent seller listing environments and traces on DataVendor.
