# English for Machines

**Code-graded RL environments and verified agent traces for reinforcement learning with verifiable rewards (RLVR), offline SFT/DPO, and deterministic AI agent evaluation.**

Every environment ships as a Docker-packaged MCP runtime with a deterministic code verifier (**compiled zero-dependency Rust** or **Lean 4 formal kernel**, with **0 LLM judges**) and a **runnable free sample** on [DataVendor](https://datavendor.ai) so teams can run the grader locally before buying.

- **YouTube Technical Series:** [@english_for_machines](https://www.youtube.com/@english_for_machines) (12 deep-dive episodes + 24 Shorts)
- **Machine-Readable Catalog (for buyer agents):** [llms.txt](./llms.txt) | [catalog.json](./catalog.json)
- **Engineering Reference:** [ARCHITECTURE.md](./ARCHITECTURE.md)
- **Direct / Custom Lab Inquiries:** DM [@Machinegodx](https://x.com/Machinegodx) on X, open an issue on this repository, or submit an offer directly on any [DataVendor](https://datavendor.ai) listing

---

## Environment & Trace Families

| Family | Scale & Verification | Highlights | Start Here (Free Sample) |
|---|---|---|---|
| **Zero-Luck Adversarial Text Games** | `100,500` procedural seeds (`Upstream`) + `10` kinematic tiers (`Park It`) | Exact minimax oracle, `66` shortcut bots blocked at `0.0%`, reference solver `500/500`, compiled Rust engine | [Upstream](https://datavendor.ai/listings/6928638f-dcce-4f4b-94ce-569fb6264d4e) / [Park It](https://datavendor.ai/listings/862872f3-d36a-4492-8b9b-0cf932c42fac) |
| **Formal Math (Lean 4 + Rust Checker)** | `40` Golden Lean 4 obligations + `39` verified proof traces (`17` DPO pairs) | Cleanroom proof language checks 6-proof suite in `31 ms` vs `23.8 s` (`750x` faster), compiles zero-sorry to Lean 4 | [Formal Math Pack](https://datavendor.ai/listings/1f95a11a-b083-4179-b4e3-b73a1d2942be) / [Math Traces](https://datavendor.ai/listings/aed1e6cd-1906-45dd-bd47-68e8657e8aaa) |
| **4K Multimodal VLM Tool Use** | `26` Golden 4K tasks across `15` synthetic worlds + Exclusive Frontier/Mid/Small packs | `3840x2400` exhibits, compiled Rust grader (`mme-grader 0.1.0`), calibrated Gemini 4 Neon frontier fails, `83.3%` open-weight VLM headroom | [Frontier Pack (Neon Fails)](https://datavendor.ai/listings/7ce71a26-16b2-48f7-8b31-22ed93f8955d) / [Multimodal Bundle](https://datavendor.ai/listings/7c34b97a-00be-4d9f-baf0-26ecfbcf035e) |
| **Enterprise & Science Synthetic Companies** | `460` Golden tasks across `7` invented domains + Exclusive Frontier/Mid/Small packs | Up to `314` cross-linked files + `3` stateful simulated apps, compiled Rust grader (`factory_core`), `38.5%` open-weight headroom | [Enterprise Bundle (35 samples)](https://datavendor.ai/listings/d5ffac9f-9a9b-4f65-9a4c-2d2758216335) |
| **Verified MIT DeepSeek Agent Traces** | `700` code-verified passing SFT traces + `154` DPO pairs (`1,000` graded runs) | Strictly separate SKU from Task Packs; 100% permissively licensed MIT DeepSeek provenance on zero-PII synthetic worlds | [All-Domains Traces](https://datavendor.ai/listings/416f5a24-a36f-4f40-83c4-f7c1505ae3d8) / [Cross-Domain Sampler](https://datavendor.ai/listings/fe9e3889-242b-4e97-945c-1337c37ff731) |

---

## Live DataVendor Catalog (48 Listings)

Every listing accepts offers on DataVendor and includes a **free sample containing the deterministic grader**. Exclusive packs are sold once and removed from every hosted platform within 30 days of sale. Task packs contain **0 model traces**; Agent Traces are sold separately with clean MIT open-weight provenance.

### Exclusive Environments (Sold Once)

| Listing | Scope | List Price | Free Sample |
|---|---|---|---|
| **Upstream, Exclusive: Fault-Finding Game** | `100,500` seeds, adversarial minimax, `0/5` Sonnet 5.5, `3/5` Opus 5.5 | `$250,000` | [Try Sample](https://datavendor.ai/listings/6928638f-dcce-4f4b-94ce-569fb6264d4e) |
| **Park It, Exclusive: Kinematic Parking Game** | `2` tasks, `10` tiers, `10,500` seeds, `0/12` Haiku, `2/12` Sonnet, `7/12` Opus | `$150,000` | [Try Sample](https://datavendor.ai/listings/862872f3-d36a-4492-8b9b-0cf932c42fac) |

### Exclusive Fail Packs (Sold Once, Zero Model Traces)

| Tier | Domain | Tasks | Measured Failure Calibration | List Price | Free Sample |
|---|---|---:|---|---:|---|
| **Frontier** | **VLM (4K)** | **3** | **Failed by Gemini 4 Neon (`0/2` on `MME_083`/`MME_084`, `1/2` on `MME_082`; Rust grader, 10/10 HUD QA)** | **`$60,000`** | [Try Sample](https://datavendor.ai/listings/7ce71a26-16b2-48f7-8b31-22ed93f8955d) |
| Frontier | Water Lab | 2 | Failed by Claude Opus 5.5 (`2/2` runs each) | `$20,000` | [Try Sample](https://datavendor.ai/listings/b40ca406-bed0-482e-bd40-eb0153d74cda) |
| **Mid** | **VLM (4K)** | **4** | **Failed by Gemini 3.8 Flash (`0/2` all 4); Gemini 4 Neon solves all (Rust grader, 10/10 HUD QA)** | **`$20,000`** | [Try Sample](https://datavendor.ai/listings/f704233a-9ec1-4622-a0e0-0edab80fe56c) |
| Mid | Water Lab | 4 | Failed by Claude Sonnet 5.5; Opus 5.5 passes | `$20,000` | [Try Sample](https://datavendor.ai/listings/cb64ae17-3810-42bf-bb9d-8cb5a69c8ede) |
| Mid | VLM (4K) | 3 | Failed by Gemini 3.8 Flash; Gemini 4 Neon passes | `$15,000` | [Try Sample](https://datavendor.ai/listings/9ff3c698-0be0-4420-b54f-d5220b27568f) |
| Mid | Sky Lab | 1 | Failed by Claude Sonnet 5.5 (`2/2`); Opus 5.5 passes | `$5,000` | [Try Sample](https://datavendor.ai/listings/78fabf90-3fe1-4a48-8744-8c6bf468c121) |
| Mid | SaaS | 1 | Failed by Claude Sonnet 5.5; Opus 5.5 passes | `$5,000` | [Try Sample](https://datavendor.ai/listings/81ed012d-27f0-48e1-9bd1-e59c373d0e01) |
| Small | Sky Lab | 7 | Failed by Claude Haiku 5.5; Sonnet 5.5 passes | `$14,000` | [Try Sample](https://datavendor.ai/listings/49d5773b-ec38-4c07-983b-cfba6a916044) |
| Small | Water Lab | 7 | Failed by Claude Haiku 5.5; Sonnet 5.5 passes | `$14,000` | [Try Sample](https://datavendor.ai/listings/2cdeb123-292f-406b-80a2-570a379a6386) |
| Small | Biocompute | 5 | Failed by Claude Haiku 5.5; Sonnet 5.5 passes | `$10,000` | [Try Sample](https://datavendor.ai/listings/bbd61e2c-f2e8-423e-951a-c656e5261177) |
| Small | Multimodal | 2 | Failed by Claude Haiku 5.5; Gemini 3.8 Flash passes | `$4,000` | [Try Sample](https://datavendor.ai/listings/6937e42c-4406-4b98-a899-4c3fd757191f) |
| Small | SaaS | 2 | Failed by Claude Haiku 5.5; Sonnet 5.5 passes | `$4,000` | [Try Sample](https://datavendor.ai/listings/3cb918f8-a770-4149-b68b-47f6ae3d7a3a) |
| Small | Assay Lab | 2 | Failed by Claude Haiku 5.5; Sonnet 5.5 passes | `$4,000` | [Try Sample](https://datavendor.ai/listings/d4e94cc4-ebaf-416b-8cb2-cb9b5ebc9bc3) |
| Small | Multimodal | 1 | Failed by Claude Haiku 5.5; Gemini 3.8 Flash passes | `$2,000` | [Try Sample](https://datavendor.ai/listings/a1281a4e-0ceb-48fc-b272-9901fd44c89c) |
| Small | Security Firm | 1 | Failed by Claude Haiku 5.5; Sonnet 5.5 passes | `$2,000` | [Try Sample](https://datavendor.ai/listings/43578c53-9dfa-4309-b56c-4be053f099cc) |

### Non-Exclusive Golden Task Packs & Samplers (For Online RLVR & Evals)

| Listing | Tasks | List Price | Free Sample |
|---|---:|---:|---|
| Enterprise & Science Golden Bundle (7 Domains) | 460 | `$368,000` | [Try Sample](https://datavendor.ai/listings/d5ffac9f-9a9b-4f65-9a4c-2d2758216335) |
| SaaS Golden Task Pack / 10-Task Sampler | 90 / 10 | `$90,000` / `$10,000` | [Full](https://datavendor.ai/listings/5dbdc3c1-41b3-4799-874f-5b3b56185c6f) · [Sampler](https://datavendor.ai/listings/96d639e7-fb2f-47d7-ac01-fca763edd73b) |
| Biocompute Lab Golden Task Pack / 10-Task Sampler | 73 / 10 | `$73,000` / `$10,000` | [Full](https://datavendor.ai/listings/eedfb7d6-84df-448a-a4fc-f1187f090806) · [Sampler](https://datavendor.ai/listings/5eec8080-8a2f-44c1-b2b8-33edaff979c9) |
| Assay Lab Golden Task Pack / 10-Task Sampler | 69 / 10 | `$69,000` / `$10,000` | [Full](https://datavendor.ai/listings/da420fd7-69ec-46c9-a713-1b8047457b0c) · [Sampler](https://datavendor.ai/listings/111c96c9-c040-4559-9d13-7ff283df0dd3) |
| Sky Lab Golden Task Pack / 10-Task Sampler | 68 / 10 | `$68,000` / `$10,000` | [Full](https://datavendor.ai/listings/7f487241-e869-4d3f-af3e-328f9569addd) · [Sampler](https://datavendor.ai/listings/d478bd21-4826-4b05-adb1-1c571f0bc22a) |
| Security Firm Golden Task Pack / 10-Task Sampler | 56 / 10 | `$56,000` / `$10,000` | [Full](https://datavendor.ai/listings/0724e86a-80e8-43b8-97d7-03c9dd55a808) · [Sampler](https://datavendor.ai/listings/5fff0c92-82c5-43a9-86f4-35274d004ce4) |
| Water Lab Golden Task Pack / 10-Task Sampler | 52 / 10 | `$52,000` / `$10,000` | [Full](https://datavendor.ai/listings/ee997aa7-7e7d-4dec-96c3-10a6891ce200) · [Sampler](https://datavendor.ai/listings/62270f9b-879e-4472-8acd-16f91ef385be) |
| Finance Firm Golden Task Pack / 10-Task Sampler | 52 / 10 | `$52,000` / `$10,000` | [Full](https://datavendor.ai/listings/b87d6cb5-f9bf-480f-b965-cf7a01b5698b) · [Sampler](https://datavendor.ai/listings/dcdfc11a-8f89-416b-890c-a2803542794f) |
| Formal Math Golden Task Pack (Lean 4) | 40 | `$40,000` | [Try Sample](https://datavendor.ai/listings/1f95a11a-b083-4179-b4e3-b73a1d2942be) |
| Multimodal Golden Bundle (v1+v2+v3) / 5-World Sampler | 26 / 5 | `$22,100` / `$5,000` | [Bundle](https://datavendor.ai/listings/7c34b97a-00be-4d9f-baf0-26ecfbcf035e) · [Sampler](https://datavendor.ai/listings/5950b46f-7502-48a5-9ca5-0dc18e60acae) |
| Multimodal Individual Packs (v1 / v3 / v2) | 16 / 6 / 4 | `$16k` / `$6k` / `$4k` | [v1](https://datavendor.ai/listings/ba31dc40-ce48-48c5-81de-befc1bbe334f) · [v3](https://datavendor.ai/listings/5dd06488-c142-44cf-9643-dfa2e78d3fe1) · [v2](https://datavendor.ai/listings/bb8e375c-de27-48bf-9d84-b1762f5c3b0e) |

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

## Direct & Custom Lab Inquiries

For exclusive fail packs, custom deterministic RLVR worlds, or multi-domain bundle licensing:
- **X (DMs open):** [@Machinegodx](https://x.com/Machinegodx)
- **Self-Serve Offers & Free Samples:** [DataVendor](https://datavendor.ai) (every listing accepts offers directly)
- **GitHub Issues:** Open an issue in [ICodeService4u/english-for-machines](https://github.com/ICodeService4u/english-for-machines/issues)

---

## Disclaimer & Provenance

Everything in our synthetic worlds is invented: companies, people, clients, vendors, lab records, filings, exhibits, and figures contain **zero real PII, real company data, or third-party proprietary task content**. English for Machines is an independent seller listing environments and traces on DataVendor.
