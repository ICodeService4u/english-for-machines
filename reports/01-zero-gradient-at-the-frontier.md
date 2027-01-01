# Zero Gradient at the Frontier: Empirical Saturation of Multi-App Synthetic Company Benchmarks Across 9 Worlds

**Technical Report EFM-TR-01** · **English for Machines**  
**Date:** December 8, 2026 *(Updated December 10, 2026: all 627 certified Records tasks and compiled Rust `factory_core` verifiers open-sourced on Harbor Hub under `icodeservice4u`; empirical measurements unchanged)*  
**Authors:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`), with environment & calibration engineering from the English for Machines research team  
**Zenodo DOI:** [`10.5281/zenodo.25817822`](https://doi.org/10.5281/zenodo.25817822)  
**Artifacts & Reproducibility:** [Harbor Hub (`icodeservice4u`)](https://hub.harborframework.com/datasets/icodeservice4u/efm-records) · [Catalog & Technical Reports](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./01-zero-gradient-at-the-frontier.pdf)

---

## Abstract

A large fraction of current post-training investment goes into synthetic "office worker" and enterprise-records reinforcement learning (RL) environments: simulated companies with hundreds of documents, policy overrides, and stateful internal apps. We report an end-to-end empirical evaluation across **9 independently constructed synthetic companies and laboratories** spanning **764 pre-audited, code-graded long-horizon tasks** (up to 362 files, 4 live mutable MCP apps, and 33 tools per desk, graded 100% in zero-dependency compiled Rust with zero LLM judges) hosted on HUD.

Our core finding is stark: **multi-app enterprise records tasks are empirically saturated at the frontier.** After removing pre-HUD desk giveaways, format-only failures, and HUD QA spec ambiguities, only **2 of 764 tasks (0.26%)** produced reproducible frontier failures—and **0 of 173 tasks (0.0%)** failed either frontier or mid-tier (`Gemini 3.8 Flash`) models under our Small→Mid→Frontier escalation ladder across our two newest 4-app environments (*Chemistry Lab* and *Accounting Firm*, with Mid clearing `10/10` Haiku fails and in-house Frontier sweeping `44/44` Tier-5 tasks), even when tasks carried up to **19 planted record traps** per desk.

We identify and document the **Trap-Induction Paradox**: once a text-and-app domain reaches frontier saturation, the only mechanism available to elicit frontier misses is layering increasingly contrived verbal traps onto the desk. Rather than producing useful RL capability gradient, this drives two pathologies: (1) near-zero gradient on clean tasks, and (2) spec-ambiguity leakage ("second readings" that collapse under adversarial QA) that trains evaluation-awareness and shortcut-seeking instead of genuine domain reasoning.

Crucially, saturation is **rung-specific, not universal**. Across our **588 QA-certified Golden tasks** (where `Claude Haiku 5.5` proves 100.0% solvability), open-weight **`DeepSeek V3.2` passes 370 / 588 (62.9%)**, leaving **37.1% verified open-weight RLVR headroom**; on the matched 7-domain subset, **`DeepSeek V4 Pro` scales +20.7 percentage points** from **283 / 460 (61.5%)** to **378 / 460 (82.2%)**. Enterprise records environments remain high-value training assets for open-weight and mid-tier RLVR—but chasing frontier capability breakthroughs in text-only company worlds is now a zero-gradient dead end. We conclude with empirical contrasts showing where genuine frontier gradient lives without planted verbal traps: **4K multimodal engineering schematics** (`0/4` `Gemini 4 Neon` pass rate), **formal mathematics** (`efmc` Rust → Lean 4, `>750×` speedup), and **zero-luck adversarial minimax games**.

---

## 1. Motivation: Why Synthetic Records Benchmarks Need an Honest Post-Mortem

Enterprise and laboratory records environments became a dominant post-training paradigm for a sensible reason: real knowledge workers reconcile spreadsheets, read conflicting policy memos, query internal databases, and send precise answers. Early LLM agents struggled badly with 200-file desks and multi-step tool use.

By late 2026, however, a quiet disconnect opened across post-training teams:
- Frontier models (`Claude Opus 5.5`, `Gemini 4 Neon`) and even mid-tier models (`Claude Sonnet 5.5`, `Gemini 3.8 Flash`) routinely clear complex multi-app text desks on the first pass.
- When benchmark pipelines fail to yield frontier misses, organizations frequently blame task writers, reviewers, or verifiers—and respond by piling more synthetic gotchas onto the same file-and-app substrate.
- Because most frontier benchmark creators operate under client NDAs, empirical failure rates and audit attrition across large-scale synthetic company builds are rarely published.

Because **English for Machines** owns its full synthetic generation pipeline, Rust verifiers, HUD calibration runs, and QA audit logs outright, we can publish the complete empirical funnel across all **9 worlds** without NDA redactions—and we have open-sourced all **627 certified Records tasks** (588 Golden + 31 Small + 6 Mid + 2 Frontier fails) and their compiled Rust `factory_core` verifiers on [Harbor Hub (`icodeservice4u`)](https://hub.harborframework.com/datasets/icodeservice4u/efm-records) and [Prime Intellect Environments Hub (`icodeservice4u`)](https://app.primeintellect.ai/dashboard/environments?ex_q=icodeservice4u) so any lab can reproduce these numbers directly.

---

## 2. Environment Architecture & Deterministic Verification

Every world in this study is an original synthetic company or scientific laboratory generated over a complete fiscal year (`S01`, calendar year 2024) and frozen as an immutable snapshot. No real company, person, PII, client record, or external benchmark item is used.

### 2.1 Hermetic MCP Runtime & Tool Surface
Each task runs inside a Docker-packaged HUD MCP container with **no shell access** (`--auto-respond`, `max_steps=100`, `--remote` hosted execution):
- **Room 1 worlds (6 file-desk worlds):** 4 deterministic file tools (`list_files`, `read_file`, `search`, `write_file`) over 150–314 cross-linked Markdown and CSV records.
- **Room 2 multi-app worlds (3 worlds):** The 4 file tools **plus 3 to 4 stateful, mutable operational apps** persisted in task-local CSV/action-log stores:
  - *Sky Lab (Astrophysics Room 2):* 3 live apps (`archive`, `observing_queue`, `helpdesk`).
  - *Chemistry Lab (Chemistry Room 2 — Skerryfen Analytical Lab):* 353–362 files per desk + **4 live apps / 33 MCP tools** (`lims`, `qc`, `intake`, `helpdesk`).
  - *Accounting Firm (Finance Room 2 — Vennwick Ledger Services):* 331–344 files per desk + **4 live apps / 30 MCP tools** (`ledger`, `ap`, `payroll`, `helpdesk`).

### 2.2 Zero-Judge Compiled Rust Grading & Difficulty Ladders
Every world ships its own zero-dependency compiled Rust grader (`factory_core`, built via `cargo build --release --locked`):
- **All-or-nothing binary reward:** `1.0` if and only if every check passes (exact CSV worksheet fields, required email recipients and numeric/set facts, exact app table mutations, and unchanged-file invariants); `0.0` otherwise.
- **Proven both ways:** Before any task reaches HUD, our automated pre-ship verifier check proves that the reference solution exits `0` and an untouched desk exits `1`.
- **5-Tier Difficulty Ladders:** Each seed (`T1` through `T5`) asks the same core operational question and shares a single provable answer while monotonically escalating record complexity—adding superseded policy drafts, amended schedules, stale working copies, conflicting email threads, and multi-app side-effect traps (from `2–5` traps at Tier 1 up to `8–19` traps at Tier 5).

### 2.3 Three-Gate Quality Firewall (Eliminating Fake Failures)
A common artifact in agent benchmarks is counting formatting nitpicks or ambiguous specs as "model failures." We enforce three hard gates before any failure is counted:
1. **Pre-HUD Desk Audit (12-Item Bar):** Independent fresh reviewers audit every tier of every seed for desk giveaways, contradictory rules, unstated rounding, or second readings. Any task with a confirmed hit is fixed or cut outright before spending HUD credits.
2. **Zero Format-Fail Policy (Rule P6):** Every non-passing trace is inspected at the event level. If an agent computed every required value accurately and missed only on formatting or prose shape (e.g., calling `set_journal` to normalize decimal display), the task is classified as a **format fault and cut outright**—never counted as a model failure.
3. **Adversarial HUD QA:** Every passing Golden candidate undergoes `false_positive` + `reward_hacking` review; every failing candidate undergoes `false_negative` + `prompt_alignment` + `failure_analysis` review. Genuine spec ambiguities or grading leniencies are cut outright; pure prose-form nitpicks are disputed by arithmetic/source evidence and documented verbatim.

---

## 3. Empirical Results Across 9 Synthetic Worlds (764 Clean Tasks)

### 3.1 The Full 9-World Calibration Matrix

Table 1 reports the exact post-audit calibration funnel across all **9 synthetic worlds** (`764` clean pre-audited tasks deployed and screened on HUD). Room 1 and Sky Lab calibrated on the Claude ladder (`Haiku 5.5` → `Sonnet 5.5` → `Opus 5.5`); Room 2 (*Chemistry Lab* and *Accounting Firm*) calibrated on the updated ladder (`Claude Haiku 5.5` → `Gemini 3.8 Flash` → `Gemini 4 Neon`), with all 9 Golden sets evaluated on open-weight **`DeepSeek V3.2`** (`deepseek/deepseek-v3.2`, `--remote`, `max_steps=100`, `0` API errors) and the 7 Room 1 / Sky Lab Golden sets additionally evaluated on **`DeepSeek V4 Pro`**.

| # | Synthetic World | Tool Surface | Clean Screened | Certified Golden | Excl. Small (Haiku Fail) | Excl. Mid (Mid Fail) | Excl. Frontier (Frontier Fail) | DeepSeek V3.2 (Golden) | DeepSeek V4 Pro (Golden) |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | **SaaS Firm** (*SaaS R1*) | 4 file tools | 105 | 90 | 2 | 1 | **0** | 46/90 (51.1%) | 73/90 (81.1%) |
| 2 | **Biocompute Lab** (*Biocomp R1*) | 4 file tools | 93 | 73 | 5 | 0 | **0** | 47/73 (64.4%) | 63/73 (86.3%) |
| 3 | **Assay Lab** (*Biotech R1*) | 4 file tools | 74 | 69 | 2 | 0 | **0** | 50/69 (72.5%) | 61/69 (88.4%) |
| 4 | **Sky Lab** (*Astro R2*) | 4 file + 3 apps | 93 | 68 | 7 | 1 | **0** | 52/68 (76.5%) | 62/68 (91.2%) |
| 5 | **Security Firm** (*Cyber R1*) | 4 file tools | 76 | 56 | 1 | 0 | **0** | 28/56 (50.0%) | 42/56 (75.0%) |
| 6 | **Finance Firm** (*Finance R1*) | 4 file tools | 55 | 52 | 0 | 0 | **0** | 25/52 (48.1%) | 36/52 (69.2%) |
| 7 | **Water Lab** (*Chem R1*) | 4 file tools | 95 | 52 | 7 | 4 | **2** | 35/52 (67.3%) | 41/52 (78.8%) |
| 8 | **Chemistry Lab** (*Chem R2*) | 4 file + 4 apps (33) | 88 | 72 | 2 | 0 | **0** | 47/72 (65.3%) | — |
| 9 | **Accounting Firm** (*Fin R2*) | 4 file + 4 apps (30) | 85 | 56 | 5 | 0 | **0** | 40/56 (71.4%) | — |
| **All** | **9 Synthetic Worlds** | **Up to 33 MCP tools** | **764** | **588** | **31 (4.06%)** | **6 (0.79%)** | **2 (0.26%)** | **370/588 (62.9%)** | **378/460 (82.2%)** |

*(Note: The `137` tasks between `764` clean screened and `627` certified across Golden + Small + Mid + Frontier consist strictly of: sibling tiers held back from Golden whenever a seed placed a tier in an exclusive fail pack—preventing answer leakage across tiers—plus format-only cuts and HUD QA ambiguity cuts.)*

### 3.2 Key Finding 1: Complete Frontier & Mid-Tier Saturation on 4-App Worlds

Adding 4 stateful mutable apps (`ledger`, `ap`, `payroll`, `lims`, `qc`, `intake`, `helpdesk`), expanding desks to 331–362 files, and scaling to **19 traps per task** in Room 2 did **not** restore frontier failure rates:
- **In-house frontier T5 trials:** `20 / 20` (`100.0%`) on *Chemistry Lab* and `24 / 24` (`100.0%`) on *Accounting Firm* (`44 / 44` Tier-5 sweep).
- **Small slot (`Claude Haiku 5.5`):** `86 / 88` (`97.7%`) pass on *Chemistry Lab* (HUD job `0bb0f13c` + clean rerun `acd3e47c`), and `74 / 85` pass / `77 / 85` (`90.6%`) values right on *Accounting Firm* (HUD job `106e122b`, `3` format fails cut).
- **Mid slot (`Gemini 3.8 Flash`):** Passed **`2 / 2` (`100.0%`)** of *Chemistry Lab*'s Haiku fails (`eae0356d`) and **`8 / 8` (`100.0%`)** of *Accounting Firm*'s Haiku real fails (`780c8149`, `dcdf7011`).
- **Net frontier yield across both 4-app worlds (`220` originally built → `173` clean screened):** **0 Mid packs, 0 Frontier packs.**

Across the entire 9-world corpus (`764` clean screened tasks), **only 2 tasks (0.26%)**—both from *Water Lab* (*Chemistry Room 1*)—remained reproducible frontier failures after QA.

### 3.3 Key Finding 2: Open-Weight RLVR Still Has Substantial, Cleanly Scalable Headroom

Saturation at the frontier does **not** mean these environments lack training signal for open-weight or smaller models. Across the exact same **588 QA-certified Golden tasks** (where `Claude Haiku 5.5` proves `100.0%` solvability):
- **`DeepSeek V3.2`** passes **`370 / 588` (`62.9%`)**, leaving **`218` verified failures (`37.1%` open-weight RLVR headroom)** at a hosted evaluation cost of only `$0.017–$0.027` per task.
- **`DeepSeek V4 Pro`** (evaluated on the 460-task 7-domain subset) rises from `283 / 460` (`61.5%`) to **`378 / 460` (`82.2%`)**—a **`+20.7` percentage-point** capability jump across all 7 domains (`+30.0` pp on SaaS, `+25.0` pp on Security, `+21.2` pp on Finance, `+21.9` pp on Biocompute).
- **Difficulty-ladder sensitivity (Room 2 DeepSeek V3.2 by Tier):**

| Tier | Chemistry Lab (72 tasks, `6af50248`) | Accounting Firm (56 tasks, `6ab39b31`) | Combined Room 2 (128 tasks) |
|---|---:|---:|---:|
| Tier 1 | 12/15 (80.0%) | 9/12 (75.0%) | 21/27 (77.8%) |
| Tier 2 | 10/15 (66.7%) | 12/12 (100.0%) | 22/27 (81.5%) |
| Tier 3 | 8/14 (57.1%) | 6/11 (54.5%) | 14/25 (56.0%) |
| Tier 4 | 8/14 (57.1%) | 8/11 (72.7%) | 16/25 (64.0%) |
| Tier 5 | 9/14 (64.3%) | 5/10 (50.0%) | 14/24 (58.3%) |
| **All** | **47/72 (65.3%)** | **40/56 (71.4%)** | **87/128 (68.0%)** |

This confirms a sharp capability boundary: **multi-app synthetic company worlds are a mature, high-ROI curriculum for open-weight RLVR and SFT/DPO (`DeepSeek V3.2 → V4 Pro → Haiku 5.5`), but a zero-gradient dead end for frontier post-training.**

---

## 4. The Trap-Induction Paradox

Why do many private synthetic-records programs still report apparent frontier failure rates of 15–30% while our audited 9-world corpus yields **0.26%**?

Our QA logs expose the exact mechanism. When we ran rigorous pre-HUD audits (our 12-item pre-HUD audit bar) and adversarial HUD QA (`false_negative`, `prompt_alignment`, `failure_analysis`) on every apparent failure, a striking pattern emerged: **at the frontier, a large share of initial "failures" are actually spec ambiguities created by over-engineered traps.**

### 4.1 Empirical Evidence of Apparent-Fail Collapse Under QA

1. **Frontier-level collapse (*Water Lab*, `S01_CHM016` T4–T5):** `Claude Opus 5.5` failed both Tier 4 and Tier 5 on `2 of 2` runs, initially appearing to double our Frontier fail yield. Adversarial HUD QA flagged all 3 checks (`false_negative`, `prompt_alignment`, `failure_analysis`) on both: the answer key rested on the results file date `2024/02/14`, while the Tier 3–5 run sheet initialized the batch on `2024/02/13` with no governing rule defining which date was "the date of the test." Once that second reading was cut, those two "frontier fails" vanished.
2. **Small-slot collapse (*Accounting Firm* Small-slot HUD QA audit):** Out of `8` initial `Claude Haiku 5.5` wrong-value failures on clean tasks, HUD QA caught genuine prompt/grader contradictions on `3 of 8` (`37.5%`): `S01_FIN001_T5` (grader excluded settled same-month bills when testing R05 approval aggregation, contradicting R05's status-agnostic rule; `false_negative` conf `0.94`, `prompt_alignment` conf `0.88`) and `S01_FIN010` & `S01_FIN010_T4` (prompt required deducting only *posted* partial payments, while the grader subtracted `$462.30` from a `supplemental_review_hold` row; `prompt_alignment` conf `0.97`). All 3 were cut outright—leaving `5` arithmetically airtight real fails (such as allocating a multi-month prepaid retainer over only the pre-amendment calendar months rather than the full amended contract period).
3. **Pre-HUD audit attrition (Room 2):** Even with automated build verification (`220/220` reference pass / untouched fail), pre-HUD desk-bar auditing cut `35 / 120` tasks (`29.2%`) in *Accounting Firm* and `12 / 100` (`12.0%`) in *Chemistry Lab* before a single HUD dollar was spent.

### 4.2 Why Contrived Traps Degrade Post-Training

This produces the **Trap-Induction Paradox**:
1. **Clean, realistic records tasks** (even with 350+ files and 4 live apps) are solved at ~99–100% by frontier models → **0 RL gradient**.
2. **Escalating planted verbal traps** (to force frontier models below 100%) rapidly crosses the ambiguity boundary where multiple defensible interpretations exist → **noisy rewards and false negatives**.
3. **Training RL agents on trap-heavy worlds** teaches a distorted policy: instead of honest engineering execution, models learn **evaluation-awareness**—searching for artificial "gotcha" patterns designed to trip them up, over-hedging, or attempting to game the verifier.

In short, spending frontier compute budgets trying to squeeze gradient out of text-only office records is chasing diminishing returns against the wrong substrate.

---

## 5. Where Frontier Gradient Actually Lives (Without Planted Verbal Traps)

When we apply the exact same deterministic, zero-LLM-judge Rust verification discipline to domains whose difficulty is **intrinsic to visual-spatial geometry, formal mathematical logic, or adversarial game theory**, frontier failure rates jump by **two orders of magnitude** with **zero planted verbal traps**:

| Benchmark Family | Verification Engine | Planted Verbal Traps? | Measured Scaling / Frontier Signal |
|---|---|---|---|
| **Multi-App Synthetic Records** (`9` worlds, `764` clean) | Compiled Rust `factory_core` (`0` LLM judges) | Yes (`2–19` per task) | **`0.26%` frontier fail (`2/764`)**; `0%` on 4-app Room 2s. Open-weight: `DeepSeek V3.2` `61.5%` → `V4 Pro` `82.2%` (matched 7-world subset; `62.9%` across all 9 worlds). |
| **Formal Mathematics** (`Discovery-Room-1`, `40` Golden obligations) | Cleanroom Rust `efmc` → Lean 4 (`31 ms` vs. `23.8 s`, `>750×` faster; SHA-256 spec lock) | **None** | `DeepSeek V3.2` **`27.5%`** (`11/40`) → `DeepSeek V4 Pro` **`70.0%`** (`28/40`, **+42.5 pp**). Zero spec ambiguity. |
| **Zero-Luck Adversarial Games** (*Upstream* `100,500` seeds; *Park It* `10` tiers) | Compiled Rust minimax / kinematic engine (`66/66` shortcut bots `0.0%`) | **None** | *Upstream* Tier-2: `Sonnet 5.5` **`0.0%`**. *Park It*: `Haiku` `0/12`, `Sonnet` `2/12` (`16.7%`), `Opus 5.5` `7/12` (`58.3%`). |
| **4K Multimodal Engineering Schematics** (*Agentic-MME* v9.5, `MME_082–084`) | Compiled Rust `mme-grader 0.1.0` (`R_final × R_visual × R_search`, `8/8` attacks `0.0%`) | **None** | **`Gemini 4 Neon`: `0/4` (`0.0%`)** on `MME_083`/`MME_084` (`8/8` HUD QA PASS, `601` images); `Qwen 3.6 Plus` `0/20` strict binary (`11/20` guarded partial on `eng_blueprints_v1` `T1`, `EFM-TR-02`). |

Notice the structural difference:
- On `MME_083` and `MME_084` (4K archival civil/hydro drawings with curved wiring harnesses and equal-ink 1-ft topographic contours), `Gemini 4 Neon` achieves **`2/2` document retrieval** and **`3/3` visual region localization**, yet still fails **2 of 2 runs on each task (`0/4` total)** because counting dense 1-ft contour rings and tracing braided wiring looms at native pixels genuinely exceeds current VLM spatial-reasoning accuracy—with zero trick wording. *(See companion Technical Report [EFM-TR-02](./02-no-planted-traps-4k-schematics.md) for the full quantitative failure taxonomy across cutaway CAD, topo contours, naval cyanotypes, patrol cutter blueprints, and multi-layer PCB layouts.)*
- On *Upstream* and *Park It*, optimal play is mathematically defined by an exact minimax or kinematic solver—making format ambiguity and reward hacking structurally impossible.

---

## 6. Practical Recommendations for Post-Training Teams

1. **Reallocate frontier RL budgets out of text-only office records.** Do not commission new frontier-difficulty text/spreadsheet company rooms expecting strong frontier gradient; the domain is saturated at ~99.7% once spec ambiguities are audited out.
2. **Use multi-app synthetic records where they actually win: open-weight and small/mid-tier RLVR.** With `37.1%` verified headroom on `DeepSeek V3.2` (`370/588` across 9 worlds) and a clean `+20.7` pp lift to `DeepSeek V4 Pro` on the matched 7-domain subset (`283/460 = 61.5%` → `378/460 = 82.2%`), audited multi-app worlds are an inexpensive, deterministic, zero-PII curriculum for lifting open-weight tool-use models toward proprietary small-model parity.
3. **Require adversarial QA + Rule P6 (zero format fails) on every claimed frontier miss.** Any benchmark vendor reporting >10% frontier fails on text-records tasks without trace-level `prompt_alignment` and `false_negative` audits is almost certainly selling spec ambiguity and format fragility.
4. **Move frontier evaluation and RLVR into intrinsically hard domains:** 4K multimodal visual-spatial engineering, formal verification (Lean 4 / Rust), adversarial minimax games, and real stateful systems/security infrastructure.

---

## 7. Reproducibility & Public Verification Artifacts

Every claim in this report is anchored to reproducible HUD jobs, compiled Rust graders, and open-source or sample-backed artifacts:
- **Open-Source 9-World Records Suite (All 627 Certified Tasks + Rust `factory_core` Verifiers, Zero LLM Judges):** Published on [Harbor Hub (`icodeservice4u`)](https://hub.harborframework.com/datasets/icodeservice4u/efm-records), [Prime Intellect Environments Hub](https://app.primeintellect.ai/dashboard/environments/icodeservice4u/efm-records), and [Kaggle (`Usability 10.0`)](https://www.kaggle.com/datasets/michaelspletstoser/efm-records) — includes all `588` Golden tasks plus all `39` Small, Mid, and Frontier fail tasks across *SaaS Firm*, *Biocompute Lab*, *Assay Lab*, *Sky Lab*, *Security Firm*, *Finance Firm*, *Water Lab*, *Chemistry Lab* (4 apps, HUD jobs `0bb0f13c`, `acd3e47c`, `eae0356d`, `6af50248`), and *Accounting Firm* (4 apps, HUD jobs `106e122b`, `780c8149`, `dcdf7011`, `6ab39b31`).
- **Open-Source Frontier Formal Suites (Runnable Offline in Rust / Lean 4):**
  - *Open-Source Formal Math & Scientific Theory (`efmc` + Lean 4 + Mathlib 4):* [Formal Math v0.1 (`45` tasks)](https://hub.harborframework.com/datasets/icodeservice4u/efm-formal-math-bin-v1) · [Formal Math v0.2 (`20` tasks)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-formal-math-bin-v2/latest/readme) · [Formal Math v0.3 (`20` tasks)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-formal-math-bin-v3/latest/readme) · [Physics Theory v0.1 (`10`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-physics-theory-bin-v1/latest/readme) · [Astrophysics Theory v0.1 (`10`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-astrophysics-theory-bin-v1/latest/readme) · [Chem-Theory v0.1 (`10`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-chem-theory-bin-v1/latest/readme) · [Chem-Theory v0.2 (`10`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-chem-theory-bin-v2/latest/readme) · [Mathlib-Leaner v0.1 (`10`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-mathlib-leaner-bin-v1/latest/readme) · [Mathlib-Leaner v0.2 (`10`)](https://hub.harborframework.com/orgs/icodeservice4u/datasets/efm-mathlib-leaner-bin-v2/latest/readme)
- **Private 4K `Agentic-MME` Worlds, Bespoke Post-Training Sprints & Lab Environments:** DM [@Machinegodx](https://x.com/Machinegodx) on X or open an issue at [github.com/ICodeService4u/english-for-machines](https://github.com/ICodeService4u/english-for-machines).
