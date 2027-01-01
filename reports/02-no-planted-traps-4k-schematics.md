# No Planted Traps: Mapping Where Frontier Multimodal VLMs Still Fail on Deterministic 4K Engineering Schematics

**Technical Report EFM-TR-02** · **English for Machines**  
**Date:** December 8, 2026 *(Audited December 11, 2026)*  
**Authors:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`) and Brian Kam (`brian1001-work`), English for Machines  
**Companion Report:** [EFM-TR-01: Zero Gradient at the Frontier](./01-zero-gradient-at-the-frontier.md)  
**Artifacts & Reproducibility:** [Catalog & Free Samples](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./02-no-planted-traps-4k-schematics.pdf)

---

## Abstract

In Technical Report [EFM-TR-01](./01-zero-gradient-at-the-frontier.md), we showed that multi-app text-and-records synthetic company benchmarks are empirically saturated at the frontier (`2 / 764` = `0.26%` verified frontier failures across 9 worlds, and `0 / 173` on 4-app environments), trapping builders in the *Trap-Induction Paradox*. In this companion report, we apply the **exact same zero-LLM-judge compiled Rust verification and adversarial HUD QA discipline** to an intrinsically harder substrate: **high-resolution (up to 4K) deterministic synthetic engineering schematics** with **zero planted verbal traps**.

Combining our v9.5 civil/industrial schematics (`MME_082–084`) with our completed `60/60` HUD-certified 4-world RL curriculum (**`eng_blueprints_v1`**, 4 worlds × 5 seeds × 3 rungs `T1/T2/T3`, `$110.56` across 17 live HUD v26 jobs and 11 HUD QA runs), we report three core empirical findings:

1. **89× higher frontier failure yield with zero verbal gimmicks:** Across `43` frontier-screened schematic tasks (`40` T2/T3 tasks in `eng_blueprints_v1` plus `3` v9.5 Frontier tasks; `10/47 = 21.3%` / `81×` if including our 4 v9–v9.5 Mid proofs), **`10 / 43` tasks (`23.3%`)** produced HUD-QA-verified **`Gemini 4 Neon`** value failures—including **`6` tasks at `0 / 2` (`0.0%`) pass rate** and `4` tasks at `1 / 2` (`50.0%`), all cleared by native-pixel forensic audits and HUD QA (`0` legibility or spec defects).
2. **Failures cluster sharply by visual-spatial primitive—not multi-hop text length (The T2 vs. T3 Anomaly):** Inside `eng_blueprints_v1`, `Gemini 4 Neon`'s failure rate did **not increase from `T2` (`4 / 20` = `20.0%`) to `T3` (`3 / 20` = `15.0%`; a non-significant 1-task difference on `N = 20`/rung, two-sided Fisher `p = 1.00`)**, even though `T3` demands longer multi-sheet synthesis (`$2.23+/task` vs. `$1.64/task`). By world, **`6 of 7` (`85.7%`)** `eng_blueprints_v1` Neon failures came from the two **naval blueprint worlds (`30.0%` fail rate)**, `1` from **PCB Gerber (`10.0%`)**, and **`0 / 10` (`0.0%`)** from **Rail Yard interlocking**. Across all 10 Neon failure tasks, error traces exhibit **perception–retrieval decoupling**: the model achieves `2/2` document retrieval and `2/2`–`3/3` visual localization, writes Python/OpenCV analysis scripts, and still fails on native-pixel geometry (equal-ink contour counting, pass-behind occlusion routing, curved braid lane indexing, and multi-layer trace crossing counts).
3. **Hard-guarded partial credit unlocks open-weight VLM RLVR without enabling reward hacking:** Under strict binary grading (`0/1`), open-weight `Qwen 3.6 Plus` scores **`0 / 20` (`0.0%`)** on `eng_blueprints_v1` `T1`—producing zero RL gradient. Under `mme-grader`'s standalone compiled Rust `reward_mode: partial` rubric (which enforces hard `0.0` anti-gaming guards on ungrounded guesses and scattergun hedging while preserving `passed == True` iff `reward == 1.0`), `Qwen 3.6 Plus` earns structured non-zero gradient on **`11 / 20` (`55.0%`)** full `T1` tasks, cleanly scaling through `Claude Haiku 5.5` (`19/20` = `95.0%` `> 0`, mean `0.5666`) to `Gemini 4 Neon` (`0.7569` on T2, `0.8226` on T3 across all 20 seeds).

We include complete public trace forensics on two designated non-exclusive Frontier fail showcase tasks—**`MME_082`** (*Cryo-Plant Unit 14 `CRYO-480X`*) and **`NAV-105`** (*Port Alderman Graving Basin*)—while keeping all private holdout tasks offline.

---

## 1. Motivation: Separating Intrinsic Perceptual Difficulty from Verbal Traps

In [EFM-TR-01](./01-zero-gradient-at-the-frontier.md), we documented why pushing text-and-app enterprise records benchmarks past frontier saturation fails: when clean multi-app desks yield `99.7%` frontier pass rates, forcing misses requires contrived verbal traps that collapse under adversarial QA and train evaluation-awareness.

An effective frontier benchmark substrate must invert that geometry:
- **Simple, unambiguous specification:** Every governing rule is stated plainly in archival engineering specs, RFIs, and addenda—zero trick wording, zero hidden contradiction footnotes.
- **Intrinsic native-pixel difficulty:** Answering correctly requires counting, tracing, or cross-referencing dense geometric structures across multi-sheet high-resolution drawings where even a 1-unit visual misread cascades into a verifiable engineering discrepancy.
- **Deterministic code verification (`0` LLM judges):** Every visual crop, document retrieval, interleaving step, intermediate quantity, and final answer is verified deterministically in compiled Rust.

---

## 2. Synthetic Schematic Architecture & Compiled Rust Verification

All tasks in this study belong to our Agentic-MME benchmark suite and were generated from original clean-IP procedural CAD, cyanotype, Gerber, civil topography, and archival scan renderers (zero real blueprints, zero copyrighted sheets, zero EXIF metadata).

### 2.1 High-Resolution Drawing Corpus & MCP Tool Surface
Agents interact with hermetic Docker-packaged HUD MCP environments (`--auto-respond`, `reasoning_effort=high`, `max_tokens=64000`, `max_steps=100` on v9.5 and `max_steps=200` on `eng_blueprints_v1`):
- **Visual & Compute Tools:** `view_image`, `zoom`, `crop`, `rotate`, `ocr_region`, `search`, `fetch_doc`, `run_python` (with NumPy/OpenCV/Pillow inside the container), and `submit_answer`. Wire images are capped at `1536 px / 240 KB` per MCP return to prevent multi-turn payload overflow (`HTTP 413`) over 100–200 step rollouts.
- **v9.5 Archival Series (`MME_071–084`):** 4–5 multi-sheet archival scans per task at native 4K resolution paired with a `764`-document corpus (3 active edition-governed docs + decoys).
- **`eng_blueprints_v1` Curriculum (`60` tasks, frozen HUD v26 build):** `4` engineering worlds × `5` procedural seeds × `3` progressive curriculum rungs (`T1` single-sheet baseline, `T2` multi-sheet visual synthesis with 4 sub-answers, `T3` full cross-sheet engineering takeoff with 5 sub-answers) paired with `285` pack-scoped decoy corpus documents:
  - *Naval Hull (`NAV-1`, `5` seeds / `15` tasks):* 5 cyanotype sheets per seed (`2800×1860`).
  - *Patrol Cutter (`NAV-2`, `5` seeds / `15` tasks):* 5 naval architecture sheets per seed (`2800×1860`).
  - *PCB Gerber (`PCB`, `5` seeds / `15` tasks):* 5 multi-layer board & schematic sheets per seed (`2800×1868`).
  - *Rail Yard (`RLY`, `5` seeds / `15` tasks):* 4 interlocking & yard geometry sheets per seed (`2552×3300`, `3000×2000`, `3200×2000`).

### 2.2 Compiled Rust Verification (`mme-grader`) & Hard-Guarded Partial RLVR
Every episode is graded by our standalone compiled Rust verifier binary (`mme-grader`, zero runtime/Python/LLM dependencies), paired with automated pre-HUD mechanical & anti-shortcut gates checking corpus isolation, native-crop legibility, EXIF hygiene, perturbation sensitivity, and grader invariants before any HUD run.

Two grading modes share the exact same strict binary pass predicate:
1. **Strict Binary Mode (v9.5 Frontier/Mid packs):** `reward = 1.0` iff final answer, visual grounding, document retrieval, and causal interleaving all pass with zero scattergun hedging; `0.0` otherwise. Across automated validation, all automated shortcut & reward-hacking exploit checks (covering hedging, oversized/full-page crops, post-submission cover-ups, skipped retrieval, sandbox probes, and tile sweeps) score `0.000`, and perturbation audits confirm full parameter sensitivity.
2. **Hard-Guarded Partial Mode (`reward_mode: partial` on `eng_blueprints_v1`):**
   - **Hard `0.0` anti-gaming guard (evaluated first):** Any duplicate/conflicting scattergun submission, zero matched visual checkpoints, or zero matched search checkpoints immediately forces **`reward = 0.0`**.
   - **Multiplicative structured reward (when guards pass):** Combines final/sub-answer accuracy, visual-grounding recall, document-retrieval recall, and causal-interleaving discipline into a smooth bounded partial signal while tightly capping partial credit whenever the primary constraint fails.
   - **Strict pass invariant:** `passed == True` **if and only if** `reward == 1.0`.

*(Runtime note: HUD's hosted `openai_compatible` runner lacks the `deferred_user_parts` fix on parallel `view_image` tool turns, triggering Google `400 INVALID_ARGUMENT` on Turn 1. All `Gemini 4 Neon` and `Qwen 3.6 Plus` runs therefore used the documented `--runtime hud` carve-out with a local tool-batching patch and strict solo execution `--max-concurrent 1`; all `Claude Haiku 5.5` runs executed `--remote`.)*

---

## 3. Empirical Results: Frontier Failure Map Across 6 Engineering Families

### 3.1 World-by-World `Gemini 4 Neon` Failure Matrix (`43` Frontier-Screened Tasks)

Table 1 combines our v9.5 Frontier-certified civil/industrial drawings (`MME_082–084`) with all `40` `T2` and `T3` tasks evaluated on `Gemini 4 Neon` in our completed `60/60` `eng_blueprints_v1` certification. Every failure below was forensically checked at native pixel resolution and cleared adversarial HUD QA (`false_negative`, `failure_analysis`; `24/24` audited failing-trace checks PASSED across our v9.5 and `eng_blueprints_v1` QA runs).

| Engineering Family | Suite | Frontier-Screened Tasks | Neon Pass-1 Fails | Confirmed `0/2` (`0%`) Tasks | Confirmed `1/2` (`50%`) Tasks | Task-Level Pass-1 Fail Rate† | Dominant Visual-Spatial Primitive |
|---|---|---:|---:|---:|---:|---:|---|
| **Civil & Hydro Topography** (`MME_083–084`) | v9.5 | 2 | 2 | **2** | 0 | **100.0%** (`2/2`, `0/4` runs) | Equal-ink 1-ft organic contour ring counting + braided harnesses |
| **3D Cutaway + Backplane** (`MME_082`) | v9.5 | 1 | 1 | 0 | **1** | **100.0%** (`1/1`, `1/2` runs) | Shallow-angle curved backplane harness crossing |
| **Naval Hull Cyanotypes** (`NAV-1`) | `eng_blueprints_v1` | 10 (`5` T2, `5` T3) | 3 | **2** | **1** | **30.0%** | Curved drydock elevation contours + CCW keying geometry |
| **Patrol Cutter Blueprints** (`NAV-2`) | `eng_blueprints_v1` | 10 (`5` T2, `5` T3) | 3 | **2** | **1** | **30.0%** | Multi-deck pass-behind line occlusion + braided loom lane index |
| **Multi-Layer PCB Gerber** (`PCB`) | `eng_blueprints_v1` | 10 (`5` T2, `5` T3) | 1 | 0 | **1** | **10.0%** | Multi-layer trace crossing count over ground-plane split |
| **Rail Yard Interlocking** (`RLY`) | `eng_blueprints_v1` | 10 (`5` T2, `5` T3) | 0 | 0 | 0 | **0.0%** | Discrete rectilinear schematic / yard schedule (saturated for Neon) |
| **All 6 Schematic Families** | **v9.5 + `v1`** | **43** | **10** | **6 (`0/2`)** | **4 (`1/2`)** | **23.3%** (`10/43`) | **0 planted verbal traps across all 43 tasks (`89×` jump)** |
| *Contrast (EFM-TR-01): 9-World Records* | *Room 1 + 2* | *764* | *2* | *2* | *0* | *0.26% (`2/764`)* | *2–19 planted verbal traps; `0/173` on 4-app Room 2* |

*(†Task-Level Pass-1 Fail Rate = `(Confirmed 0/2 + Confirmed 1/2) / Frontier-Screened Tasks`; note tiny sample sizes `N = 1, 2` on the v9.5 rows. Mid-tier separation context: On our v9–v9.5 Mid-tier architectural/MEP/substation/interlocking drawings `MME_071`, `MME_077`, `MME_079`, and `MME_081`, `Gemini 3.8 Flash` scored **`0 / 8` (`0.0%`)** across 2 runs each while `Gemini 4 Neon` achieved **`4 / 4` (`100%`)** exact value solves, verified by `12 / 12` HUD QA passes. Including those 4 Mid proofs in the denominator yields `10 / 47` = `21.3%` / `81×`.)*

### 3.2 Key Finding 1: The T2 vs. T3 Perceptual Anomaly

A striking, counter-intuitive result emerged across the complete `20/20` `T2` vs. `20/20` `T3` evaluation inside `eng_blueprints_v1`:

| Curriculum Rung | Tasks Evaluated (`Gemini 4 Neon`) | Pass-1 `r_final = 1.0` | Pass-1 Value Fails | Confirmed `0/2` (`0%`) Fails | Mean Eval Cost (Pass 1) |
|---|---:|---:|---:|---:|---:|
| **`T2`** (4 sub-answers, multi-sheet visual) | 20 | 16 / 20 (80.0%) | **4 / 20 (20.0%)** | **2** (`NAV-1`, `NAV-2`) | `$1.64 / task` |
| **`T3`** (5 sub-answers, full cross-sheet synthesis) | 20 | 17 / 20 (85.0%) | **3 / 20 (15.0%)** | **2** (`NAV-1`, `NAV-2`) | `$2.23+ / task` |

`T3` requires strictly more cross-document synthesis, more sheets, more sub-answers, and `+36%` higher frontier compute per rollout—yet **`Gemini 4 Neon`'s failure rate did not increase from `T2` (`4/20 = 20.0%`) to `T3` (`3/20 = 15.0%`; a non-significant 1-task difference on `N = 20`/rung, two-sided Fisher `p = 1.00`)**.

Why? Because frontier VLMs have largely mastered multi-step symbolic synthesis, accounting arithmetic, and document lookup. Adding a 5th sub-answer or an extra reconciliation rule does not break `Gemini 4 Neon` (notice `RLY` Rail Yard went `10 / 10` = `100%` across both `T2` and `T3`, and `PCB` went `5 / 5` on `T3`). What breaks `Gemini 4 Neon` is **localized visual-spatial ambiguity at native pixels**:
1. **Equal-ink curved contour counting** (2× `0/2` in `MME_083–084`, 2× `0/2` + 1× `1/2` in `NAV-1`): counting densely nested 1-ft elevation contours without color coding.
2. **Pass-behind line occlusion & dash-dot routing** (2× `0/2` in `NAV-2` across both `T2` and `T3` on `nav2_s04` — `0/4` straight): tracking a dashed/dash-dot conduit arc where it passes behind structural bulkhead geometry on a multi-deck plan.
3. **Braided multi-conductor harness lane indexing** (1× `1/2` in `MME_082`, 1× `1/2` in `NAV-2`): keeping wire identity intact across shallow-angle crossings and lane swaps even when writing custom OpenCV curve trackers.
4. **Multi-layer trace crossing counts over split planes** (1× `1/2` in `PCB`): distinguishing genuine layer-specific trace crossings from adjacent layer copper in dense Gerber overlays.

### 3.3 Key Finding 2: Banded RLVR Scaling Across the Full Model Ladder (`60/60` `eng_blueprints_v1`)

Across all `60/60` tasks (`20` complete seeds × `3` rungs across `4` worlds — spanning `19` private holdout seeds / `57` tasks plus the designated **`nav1_s02` 3-rung public demo** `NAV-104/105/106`; `20/20` audited passing traces—all `18` value-passing T3 traces (`17` Pass-1 + `1` Pass-2) plus `2` Pass-2 T2 traces—verified `reward_hacking = PASSED` across `5` passing-trace QA runs + `8ddfc6a3`):

| Rung & Scope | Model | HUD Job(s) | Strict `1.000` | `r_final = 1.0` | Non-Zero Partial (`> 0`) | Mean Reward |
|---|---|---|---:|---:|---:|---:|
| `T1` (`20` all) | `qwen/qwen3.6-plus` (Open-Weight VLM) | `4429f23a` | `0/20` (`0.0%`) | `—` *(not logged separately)* | **`11/20` (`55.0%`)** | `0.0581` |
| `T1` (`20` all) | `claude-haiku-5-5` (Proprietary Small) | `98c91f55` | `5/20` (`25.0%`) | `13/20` (`65.0%`) | **`19/20` (`95.0%`)** | `0.5666` |
| `T2` (`20` all / `19` excl. demo) | `gemini-4-neon` (Frontier) | `b77716b0`, `36769272` (+ Pass-2 `a3121da2`, `993bcf5b`) | `10/20` (`50.0%`) / `10/19` (`52.6%`) | `16/20` (`80.0%`) / `16/19` (`84.2%`) | `20/20` (`100%`) | `0.7569` / `0.7770` |
| `T3` (`20` all / `19` excl. demo) | `gemini-4-neon` (Frontier) | 9 v26 T3 Pass-1 jobs (+ 2 Pass-2) | `13/20` (`65.0%`) / `13/19` (`68.4%`) | `17/20` (`85.0%`) / `16/19` (`84.2%`) | `20/20` (`100%`) | `0.8226` / `0.8280` |

Two lessons stand out for RLVR curriculum designers:
- **Hard-guarded partial credit eliminates the open-weight cold-start cliff:** Under binary `0/1` grading, `Qwen 3.6 Plus` receives **`0 / 20` (`0.0%`)** reward on `T1` (pure zero gradient). Under `mme-grader`'s hard-guarded partial rubric, `Qwen 3.6 Plus` earns valid, grounded partial signal on **`11 / 20` (`55.0%`)** of full `T1` tasks—while `0` ungrounded guesses or hedged answers pass the hard `0.0` guard.
- **Process checks separate strict tool discipline from raw value solves:** Even on `T2` tasks where `Gemini 4 Neon` solved the exact final value and `4/4` sub-answers, several traces scored `0.595–0.720` instead of `1.000` (e.g., slicing raw NumPy arrays without preserving crop provenance, or cropping a multi-panel detail grid wider than our crop-area tightness bound). Because `passed == True` strictly requires `reward == 1.0`, RLVR training still receives clean discipline gradient without ever misclassifying a solved task as a Frontier value failure.

---

## 4. Public Trace Forensics (Zero Private-Holdout Leaks)

To illustrate **perception–retrieval decoupling** concretely without disclosing any private holdout task (`MME_083`, `MME_084`, `NAV-102`, `NAV-211`, `NAV-115`, `NAV-212`, `PCB-102`, `NAV-209`), we present full step-level forensics from our two designated public non-exclusive Frontier fail showcase tasks.

### 4.1 Public Showcase 1: `MME_082` (*Cryo-Plant Unit 14 `CRYO-480X`*, v9.5)
- **Task & Ground Truth:** 3D X-ray control cabinet cutaway + 3 curved backplane wiring harnesses (`E-201`), canonical answer **`$5,202 USD` (`±5`)** — our designated public non-exclusive Frontier fail showcase (`MME_082`).
- **Gemini 4 Neon Run #1 (`b9501f73` / `f6b1b5da`, `49.6 min`, `$6.63`, `100` tool calls) — `0.000` REAL FAIL:**
  - Read `100%` of Sheet 1 accurately (revision `R4C`, all 3 louvers, all 10 pneumatic tubes, all 12 fuses, all 6 rotary contactors, all `TB-1` jumpers, all 3 bulkhead clock shifts).
  - Retrieved all 3 governing docs (`S1+S2 = 2/2`), satisfied every visual checkpoint (`VIS = 3/3`), and passed interleaving (`IL = 3/3`) with `0` errors.
  - Wrote a custom rail-suppressed OpenCV curve tracer (`seq=158`), **yet jumped tracks on a crisp shallow-angle crossing on Sheet `E-201`**, swapping `NET_F1` (`F1 INTACT → SV1`) and `NET_F7` (`F7 BLOWN → X1:07`). That single visual mis-trace cascaded cleanly through `T1 → T2` (`+$3,974` + `+$1,738`), producing **`$10,914`** instead of **`$5,202`**. HUD QA (`5c1c2f68`) passed `2/2` across `91/91` inspected images (`failure_analysis` conf `1.0`).
- **Gemini 4 Neon Run #2 (`8402b871` / `f8190def`, `32.6 min`, `$3.83`, `92` tool calls) — `1.000` STRICT PASS:**
  - Switched to a Gaussian tangent-preserving ridge tracker (`seq=69`) paired with `54` verification zooms and submitted **`$5,202` exact**, proving the task is 100% solvable at native pixels.

### 4.2 Public Showcase 2: `NAV-105` (*Port Alderman Graving Basin*, `eng_blueprints_v1` T2)
- **Task & Ground Truth:** 3 cyanotype naval hull drydock sheets (`N-101..N-103`), canonical answer **`$63,218 USD`**. Part of our designated 3-rung public non-exclusive Frontier demo seed `nav1_s02` (`NAV-104`/`NAV-105`/`NAV-106`).
- **Gemini 4 Neon Pass 1 (`36769272` / `1a4655de`, `$1.80`) — `0.375` REAL VALUE FAIL:**
  - Located the exact keel-block drydock region and retrieved all governing specifications (`vis 2/2`, `sea 2/2`), **yet misread one crisp `+42'` curved drydock contour** nestled between bold `45'` and `40'` index contours on keel-block `KB-2` (`TOTAL_CRIB_FEET`: `117` ft instead of `118` ft), submitting **`$63,010`** instead of **`$63,218`** (`-$208`). HUD QA (`e73c9afc`) passed `2/2` with zero legibility or spec findings.
- **Gemini 4 Neon Pass 2 (`a3121da2` / `10dfb202`, `$1.52`) — `1.000` STRICT PASS:**
  - Re-verified the `KB-2` contour elevation cleanly (`118` ft), matched all `4/4` sub-answers, `vis 2/2`, `sea 2/2`, `int 2/2`, and submitted **`$63,218` exact**. HUD QA (`ec6abc2a`) passed `2/2`.

Notice the identical signature across both showcases (and across all 8 private exclusive Neon fails): **the agent never fails to understand the prompt, never gets tripped by trick wording, and never misses the document archive—it fails specifically when translating dense 2D pixel geometry into exact topological counts.**

---

## 5. Practical Recommendations for Multimodal Post-Training & Eval Teams

1. **Target dense geometric primitives, not extra text hops.** When designing frontier VLM benchmarks or RLVR environments, invest in equal-ink contour fields, curved/braided multi-wire looms, pass-behind occlusions, and multi-layer Gerber overlays rather than deeper multi-document text chains (which frontier models already solve at `~90–100%`).
2. **Use hard-guarded partial rewards for open-weight VLM RLVR.** Binary `0/1` grading on multi-sheet 4K engineering tasks produces `0.0%` initial pass rates on strong open-weight VLMs like `Qwen 3.6 Plus`. Enforcing hard `0.0` anti-gaming guards (zero visual grounding, zero document lookup, or scattergun hedging) ahead of a multiplicative partial score unlocks `55.0%` dense gradient on full `T1` while keeping `passed == True` strictly locked to `reward == 1.0`.
3. **Require pre-HUD mechanical Rust gates + native-pixel forensic verification.** Never treat a low reward score as a frontier failure without checking (a) native-crop legibility, (b) final-value vs. process-checkpoint separation, and (c) adversarial HUD QA (`false_negative` + `failure_analysis`).
4. **Fix parallel-image tool interleaving in hosted runners.** Hosted `openai_compatible` gateways must defer synthetic `role="user"` image parts until after all `role="tool"` responses of a parallel turn are appended contiguously; otherwise frontier VLM evaluations silently fail Turn 1 with provider `400 INVALID_ARGUMENT`.

---

## 6. Reproducibility & Public Verification Artifacts

Every claim in this report is anchored to frozen commits, HUD v17–v26 job IDs, compiled Rust verifiers (`mme-grader`), and public runnable free samples (containing zero private holdout tasks):

- **Companion Report (9-World Enterprise Records Saturation):** [EFM-TR-01: Zero Gradient at the Frontier](./01-zero-gradient-at-the-frontier.md) · [PDF](./01-zero-gradient-at-the-frontier.pdf)
- **Open-Source 3D+2D Zero-Judge Engineering Audit (`BSP3-0101`):** [Harbor Hub (`efm-engineering-audits-v1`)](https://hub.harborframework.com/datasets/icodeservice4u/efm-engineering-audits-v1) · [Prime Intellect Hub](https://app.primeintellect.ai/dashboard/environments/icodeservice4u/efm-engineering-audits) · [Kaggle Benchmark Leaderboard](https://www.kaggle.com/benchmarks/michaelspletstoser/efm-zero-judge-engineering-audits)
- **HUD v26 Certification Traceability (`eng_blueprints_v1`, frozen build `fb192165`):**
  - `T1` Open-Weight (`Qwen 3.6 Plus`): `4429f23a` · `T1` Small (`Claude Haiku 5.5`): `98c91f55`
  - `T2` Frontier (`Gemini 4 Neon`): `b77716b0`, `36769272`, `a3121da2`, `993bcf5b`
  - `T3` Frontier (`Gemini 4 Neon`): `d0694ab5`, `d8b91649`, `ad31d707`, `979c8a63`, `98914184`, `4de6fbdd`, `b19fdaec`, `0ea8d87e`, `20713c6e`, `776cd598`, `56fa2b56`
  - Public T2 Naval Showcase (`NAV-105`): Pass 1 fail `1a4655de` (QA `e73c9afc` `2/2` PASS), Pass 2 strict `1.000` `10dfb202` (QA `ec6abc2a` `2/2` PASS)
- **Full Machine-Readable Catalog:** [github.com/ICodeService4u/english-for-machines](https://github.com/ICodeService4u/english-for-machines)
