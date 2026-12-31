# A Complete Single-GPU Sovereign RLVR Post-Training Stack: Deterministic Verification, Disposable Per-Fold Stabilization, Asymmetric Forward Branching, DESA Cartridge Merging, and Zero-Forgetting Dynamic Routing

**Technical Report EFM-TR-20 (Capstone Systems Synthesis)** · **English for Machines (Julie Sovereign RLVR Lineage)**  
**Date:** December 31, 2026  
**Author:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`), English for Machines *(synthesizing solo and co-authored empirical reports [EFM-TR-01](./01-zero-gradient-at-the-frontier.md)–[EFM-TR-19](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md), including foundation studies co-authored with Brian Kam and `brian1001-work`)*  
**Zenodo DOI:** [`10.5281/zenodo.25843162`](https://doi.org/10.5281/zenodo.25843162) (Concept DOI: `10.5281/zenodo.25843161`)  
**Primary Video Brief:** [EP70 — The Complete Single-GPU Sovereign RLVR Post-Training Stack](https://www.youtube.com/watch?v=4QopEwevXJE)  
**Artifacts & Reproducibility:** [Storefront & Open Benchmarks](https://github.com/ICodeService4u/english-for-machines) · [Zenodo DOI Registry](./zenodo_dois.json) · [PDF Version](./20-complete-single-gpu-sovereign-rlvr-post-training-stack.pdf)

---

## Abstract

Contemporary post-training assumes multi-node GPU clusters: when adding a new capability degrades an earlier domain, frontier labs re-mix datasets and retrain from scratch across hundreds of accelerators. Under **single-GPU sovereign constraints**—one `96 GB` Blackwell GPU (`NVIDIA RTX PRO 6000 Blackwell`), **zero closed-model teacher distillation**, **zero external LLM API calls** in clean-room procedural synthesis, and **`$0.00` per-rollout judge API cost** via compiled Rust and Lean 4 verifiers—that brute-force multi-task replay loop is unavailable, and naive LoRA continual-learning shortcuts fail in ways that static supervised benchmarks rarely expose.

This capstone report synthesizes **nineteen consecutive empirical studies ([EFM-TR-01](./01-zero-gradient-at-the-frontier.md)–[EFM-TR-19](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md))**—spanning over `4,000` forensically audited multi-turn agent rollouts on `thinkingmachines/Inkling-2-Mini-Base` (a raw native 3-loop, 128-expert top-8 MoE base model with zero RLHF and zero chat SFT) plus earlier `24 GB` L4 and `Qwen2.5-VL-7B` proof-of-concepts—into **one complete, empirically falsified 5-layer single-GPU post-training architecture**:

1. **Layer 1 — Clean-Room Procedural Gyms, Zero-Judge Compiled Verifiers, and Serving Parity (`TR-01`–`06`, `10`–`12`):** Replaces model judges—where open-weight `Qwen3-VL-32B-Instruct` accepted `117 / 120` deliberate procedural violations and hosted `gemini-3.8-flash` abstained on `10.6%` of traces at `>1,000×` higher latency (`TR-06`)—with standalone zero-dependency compiled Rust and Lean 4 verifiers (`24.8×` faster wall-clock proof checking at `100%` `0-sorryAx` soundness in `TR-05`) and mandatory serving-parity gates (`TR-04` cross-engine `mean |Δ log p| ≤ 0.05`; Julie in-process `0.00e+00`).
2. **Layer 2 — Clean-Room Oracle RFT, Strict-Binary `Dr. GRPO`, Poisoned-Contrast Guard, and Disposable `Per-Fold Delta` Scaffolding (`TR-07`–`09`, `17`, `18`):** Solves `0%` cold tool priors via `88`-step deterministic Rust-oracle Python RFT (`0.0% → 93.18%` `run_python`; unseen pass rate `72 / 176 → 92 / 176`, `p = 0.0119` in `TR-17`), protects gradients against `4K` prompt-tax cliffs (`TR-08`) and losing partial rewards (`TR-18`), and introduces **Per-Fold Delta LoRA** (`TR-07`) as *training-time scaffolding* that slashes early looped-layer KL `10.1×` before being **unbolted to `Zero-Delta` at inference** (`46.88% → 54.17%`, `p = 0.0391`), unlocking `50/50` linear trunk breeding (`61 / 96 = 63.54%`, `records 40 / 40` in `TR-09`).
3. **Layer 3 — One-Way Forward Branching From the `Zero-Delta` Text Trunk (`TR-18`, `19`):** Exploits strongly asymmetric cross-modal transfer (`TR-19`): branching a vision specialist forward from the pure text-RLVR trunk yields a **`+39.58 pp`** zero-shot leap on unseen high-resolution engineering drawings (`15 / 48 → 34 / 48`, `p = 0.000546`, `67.9%` of the entire climb) by unlocking executive termination before `24` steps of binary `Dr. GRPO` reach `43 / 48` (`89.58%`, `+58.33 pp` vs. raw base, `p = 5.774e-8`).
4. **Layer 4 — Post-Training DESA Spectral Merging Into Ideal Cartridges (`TR-18`, `19`):** Applies zero-retrain **DESA** (*Delivered-Energy Spectral Allocation*, Zhao et al., `arXiv:2612.39741v2`, ICLR 2027) *inside compatible specialist clusters* to craft self-contained cartridges—beating linear averaging `52 / 67` (`77.61%`) vs. `45 / 67` (`67.16%`) with `0.00 pp` vision loss (`43 / 48`, `12 / 12` CAD steel PCB) and an all-time Julie 3-probe readiness high (`probes_v2 = 9 / 19 = 47.37%`).
5. **Layer 5 — `dynamic_top_1` Cartridge Routing Directly Onto Frozen Raw Base (`TR-13`–`19`):** Respects three independent falsifications of static cross-regime superposition—the `0.9965` cosine collinearity wall (`TR-13`), intrinsic looped-attention activation interference persisting even after `O-LoRA` crushed cosine overlap `269,500×` (`3.71e-6`, `TR-14`) and `166,656×` (`6.0e-6`, `-14.58 pp`, `p = 0.000122` in unconfounded `TR-16`) plus the `12 KB` MoE top-8 boundary cliff (`TR-15`), and DESA `run_python` attenuation on unrouted spreadsheets (`40 / 40 → 22 / 40`, `p = 7.629e-6` in `TR-19`). Slotting **one** self-contained `Zero-Delta` cartridge (`24.8 MB` for `96`-module text cartridges; `167` modules for multimodal DESA) per request directly onto the frozen untouched raw base (`zero_base_merge_drift = true`) delivers `100.0%` verified blind routing (`44 / 44` in `TR-16`, `68 / 68` in `TR-17`) and **exact `0.00 pp` trunk forgetting** across all three production Julie champions.

> **Relationship to Prior Art:** Individual primitives—dynamic LoRA serving (`S-LoRA`, `Punica`, `LoRAHub`), `Dr. GRPO`, `O-LoRA`, and `DESA`—are established literature that we credit explicitly in Section 5. Our original contribution is the **complete end-to-end single-GPU synthesis**, the **disposable `Per-Fold Delta` → `Zero-Delta` looped-MoE stabilizer**, the **three-mechanism falsification of universal static LoRA merging in looped MoEs**, and the **causal proof of asymmetric text-to-vision transfer versus vision-to-text tool attenuation**—all verified from raw base weights with zero closed-model teachers and zero LLM judges.

---

## 1. Introduction: Why Single-GPU Post-Training Demands a Different Architecture

Most open-weight post-training literature splits into disconnected silos. Benchmark teams ship environments without closing the RL loop; continual-learning and model-merging papers evaluate isolated weight-space operators on static SFT datasets (`GSM8K`, `MATH`, classification); and serving-system papers optimize multi-adapter batching without measuring how live multi-turn RLVR policies interfere across looped attention and sparse MoE routers. Meanwhile, frontier labs bypass continual-learning interference altogether by pooling every domain into a single multi-hundred-GPU replay run.

An independent lab or enterprise team operating on a **single `96 GB` GPU** faces four simultaneous constraints that break naive pipelines:

1. **Reward Integrity Without Judge Budgets:** Multi-turn agentic RLVR requires deterministic, fast, cheat-resistant verification; noisy model judges suffer from outcome bias or high abstention/latency while blowing up per-rollout cost.
2. **Cold-Prior Deadlocks Under Sparse Binary Rewards:** Pure online RLVR yields zero gradient when a raw base model enters a new tool-use domain at `0.0%` tool adoption (`TR-17`) or hits context-budget cliffs (`TR-08`).
3. **Looped-Architecture Gradient & Activation Interference:** Native looped transformers (such as `Inkling-2-Mini-Base`, whose 12 middle layers execute `3` recurrent folds per token across `128` top-8 MoE experts) amplify small weight perturbations across recurrent passes and discrete router boundaries (`TR-07`, `14`–`16`).
4. **Irreconcilable Behavioral Reflexes Across Domains:** High-precision spreadsheet/science agents require aggressive `run_python` execution (`40 / 40`), whereas zero-tool readiness probes and direct pixel-to-answer inspection benefit from suppressing unnecessary tool calls (`TR-18`, `19`).

Over nineteen consecutive technical reports published between December 8 and December 30, 2026, we systematically tested each naive shortcut on live multi-turn RLVR runs, logged every negative result alongside every win (`AB_REJECTED` Gate 4 decisions preserved verbatim), and kept only the layers that survived paired statistical testing and `100%` raw-trace forensic auditing (`0` `sorryAx`, `0` custom axioms, `0` spec-holes, `0` form faults, `0` NaNs).

---

## 2. The Five-Layer Sovereign RLVR Architecture

Figure 1 summarizes the complete lifecycle from clean-room environment synthesis through zero-forgetting production serving.

```text
+---------------------------------------------------------------------------------------------------+
|  LAYER 1 · CLEAN-ROOM PROCEDURAL GYMS, COMPILED RUST/LEAN 4 VERIFIERS & PARITY (TR-01..06, 10..12)|
|  Zero external LLM API calls · Zero closed teachers · $0.00/rollout judge cost · 0.00e+00 parity  |
+------------------------------------------------+--------------------------------------------------+
                                                 |
                                                 v
+---------------------------------------------------------------------------------------------------+
|  LAYER 2 · SPECIALIST TRAINING ON FROZEN RAW BASE (TR-07..09, 17, 18)                             |
|  Cold 0% tool prior -> Deterministic Oracle Python RFT -> Strict-Binary Dr. GRPO + PC-Guard       |
|  Training wheels: Per-Fold Delta (10.1x lower KL) -> UNBOLT at inference to Zero-Delta (+7.29 pp) |
|  Low-KL Trunk Breeding (r12 + r18, 50/50) -> merged_r12_r18_linear (61/96 = 63.54%, 40/40 records)|
+------------------------------------------------+--------------------------------------------------+
                                                 |
                   +-----------------------------+-----------------------------+
                   | (One-Way Forward Branching: TR-17, TR-18, TR-19)          |
                   v                                                           v
+----------------------------------------------+   +------------------------------------------------+
|  LAYER 3A · SCIENTIFIC DISCOVERY BRANCH      |   |  LAYER 3B · MULTIMODAL VLM BRANCH (+39.58 pp)  |
|  44-family 4-Realm Rust Quartet (TR-17)      |   |  Zero-shot trunk transfer: 15/48 -> 34/48      |
|  88-step Oracle RFT (0% -> 93.2% Python)     |   |  +71 vision-connector LoRA layers (r24, 24 stp)|
|  -> 64-step Dr. GRPO -> 97/176 (55.11%)      |   |  -> Binary Dr. GRPO -> 43/48 (89.58% mme_4k)   |
+----------------------+-----------------------+   +-----------------------+------------------------+
                       |                                                   |
                       | (Keep standalone Zero-Delta)                      v (LAYER 4 · DESA MERGE)
                       |                           +------------------------------------------------+
                       |                           |  Zero-Retrain DESA Spectral Merge (TR-18, 19)  |
                       |                           |  trunk + r24 (142/142 vision tensors intact)   |
                       |                           |  -> 43/48 VLM (0.00 pp loss) + 9/19 probes_v2  |
                       |                           +-----------------------+------------------------+
                       |                                                   |
                       +-------------------------+-------------------------+
                                                 |
                                                 v
+---------------------------------------------------------------------------------------------------+
|  LAYER 5 · DYNAMIC TOP-1 CARTRIDGE ROUTING ONTO FROZEN RAW BASE (TR-13..19)                       |
|  Frozen Raw Base (Inkling-2-Mini-Base, 0.00e+00 drift) + EXACTLY ONE Zero-Delta Cartridge Slot:   |
|    [Slot A] merged_r12_r18_linear  (96-mod, 24.8 MB · Text/Proofs/Records: 61/96, 40/40 records)  |
|    [Slot B] step3b_grpo_adapter    (96-mod · 4-Realm Scientific Discovery: 97/176, 89.2% python)  |
|    [Slot C] merged_multimodal_desa (167-mod · 4K VLM + Readiness Probes: 43/48 + 9/19 probes_v2)  |
|  Verified Blind Routing: 44/44 (TR-16) & 68/68 (TR-17) = 100.0% · Trunk Forgetting: EXACT 0.00 pp |
+---------------------------------------------------------------------------------------------------+
```

### Layer 1 — Clean-Room Procedural Gyms, Zero-Judge Compiled Verifiers, and Serving Parity

Every downstream RL lift collapses if the reward signal leaks shortcuts or the serving engine diverges from the training graph:

- **Eliminating Model Judges (`TR-06`, led by Brian Kam):** Across `720` multi-turn engineering traces containing `120` controlled procedural violations (correct final numeric answer paired with a deliberate process violation), open-weight `Qwen3-VL-8B-Instruct` (Hermes template) accepted `80 / 120` (`66.7%`) and `Qwen3-VL-32B-Instruct` (native template) accepted **`117 / 120` (`97.5%`)** via outcome bias / procedural false acceptance under the shared grading rule. Hosted reasoning `gemini-3.8-flash` rejected all `114 / 114` (`100%`) violations it resolved, yet failed operationally (`76 / 720 = 10.6%` schema abstentions, `2.3%` repeat flips, `>1,000×` higher latency). By contrast, our compiled Rust verifier and Python reference agreed on **`720 / 720` (`100.0%`)** at `$0.00` per-rollout judge API cost.
- **Zero-Dependency Compiled Rust + Lean 4 Verification (`TR-01`, `05`, `10`–`12`):** In `TR-05` (*Project Shannon*, co-authored with `brian1001-work`), our standalone zero-dependency Rust proof compiler `efmc v0.3.2` verified `68 / 68` (`100.0%`) Stage 2 GRPO proofs with `0 sorryAx` under live Lean 4 at a **`24.8×` wall-clock speedup** (`~99×` per core) over 4-worker Lean 4, lifting `Qwen2.5-7B-Instruct` from `0 / 80 → 54 / 80` (SFT) → **`61 / 80` (`76.25%`)** online GRPO on a single `24 GB` L4 GPU (`20.58 CU`). Across `TR-11`–`12` (extending `TR-10`), we expanded clean-room parametric synthesis to **`44` zero-dependency Rust scientific-discovery families** (`Micro` quantum, `Meso` condensed matter, `Macro` general relativity/astrophysics, and `Bio/Mind` neural dynamics) plus **`32` standalone Lean 4.37.1 files** (`0 sorryAx`), all generated with **zero external LLM API calls** and **zero closed-model teacher distillation**.
- **Mandatory Serving-Parity Gate (`TR-04`, led by Brian Kam):** In `TR-04` (*Project Laura*), `vLLM 0.35.0` without `--enable-tower-connector-lora` silently dropped all `192` ViT MLP LoRA tensors, concealing **`+24.2 pp`** (`51 / 260 → 114 / 260`, `p = 2.2 × 10⁻¹⁹`) of visual grounding gain (`TR-04` locked cross-engine parity at `mean |Δ log p| ≤ 0.05`). Every Julie training and evaluation run therefore enforces an automated in-process `EFM-TR-04` live serving parity gate (`base_diff = 0.00e+00`, `on_diff = 0.00e+00`, `zero_base_merge_drift = true`) before any checkpoint result is accepted.

### Layer 2 — Clean-Room Oracle RFT, Strict-Binary `Dr. GRPO`, and Disposable `Per-Fold Delta` Scaffolding

Once rewards are deterministic, three single-GPU training mechanics govern whether raw base weights (`0` RLHF, `0` chat SFT) actually climb without divergence:

1. **Deterministic Oracle RFT Breaks `0%` Cold Tool Priors (`TR-17`):** Direct online RLVR cannot amplify a multi-step tool-use behavior that occurs near `0.0%` frequency. In the initial direct online RLVR pilot on the `44`-family Discovery Quartet (`176` rollouts), `run_python` stayed stuck at `0.57%` (`67 / 176 → 71 / 176`, `p = 0.6076`; `45 / 128 → 44 / 128` on the non-leaked `32 / 44` subset). After our forensic audit scrubbed `19` subtle prompt hints across `12 / 44` families, synthesizing `88` steps of **clean-room oracle Python RFT** directly from our Rust verifiers (`0` closed teacher LLMs) flipped `run_python` adoption from **`0.0% → 93.18%` (`164 / 176`)**, jumped unseen holdout pass rate `72 / 176 → 92 / 176` (`52.27%`, `p = 0.0119`), and multiplied Quantum `Micro` **`3.75×` (`4 / 44 → 15 / 44`)**. Subsequent `64`-step online strict-binary `Dr. GRPO` (`kl_k3 = 0.004729`, `dropout = 0.0`, `kl_coef = 0.0`) climbed monotonically across all four realms to **`97 / 176` (`55.11%`, `+14.20 pp`, `p = 0.001868`)**, slashing all-fail families from `19 / 44 → 8 / 44` (`-57.9%`).
2. **Strict-Binary Rewards, Poisoned-Contrast Guard, and Context-Cliff Hygiene (`TR-08`, `18`):** Within a `4,096`-token single-GPU budget, `TR-08` showed that fixed programmatic tool-calling (`PTC`) prompt scaffolding triggered a **`5.0×` `context_limit` abort cliff (`4 / 96 → 20 / 96`; `4 / 56 → 19 / 56` on hard proofs)** at just `3.16%` (`6 / 190`) API adoption (`AB_REJECTED`, rolled back cleanly). In `TR-18`, pre-committed Step-8 early stopping halted zero-signal multi-turn `r23` (`games` + `schematics_2d`, `0 / 56`) while our **Poisoned-Contrast Guard** blocked `3` losing partial rewards (`0.3`) from injecting degenerate gradients when `0` true passes existed in the group.
3. **Disposable `Per-Fold Delta` Training Wheels → `Zero-Delta` Inference (`TR-07`, `09`):** On `Inkling-2-Mini-Base`'s 3-loop middle block, an exact `0`-parameter-difference control (`11,698,176` trainable params) proved that naively scaling shared LoRA rank `2.5×` (`r = 16 → 40`) yielded **`+0.00 pp`** dead capacity (`46 / 96`), whereas keeping shared `r = 16` plus `3×` zero-initialized per-fold deltas (`r_f = 8`) slashed early KL drift **`10.1×`** (`0.01186 → 0.00117`) and broke `50%` (`49 / 96`). Crucially, a `480`-rollout causal ablation revealed that **unbolting the fold deltas at inference (`Zero-Delta`, stock `r = 16`, `0` serving overhead)** removed fold-specific noise and jumped holdout pass rate **`46.88% → 54.17%` (`p = 0.0391`)**. Because low-KL training (`kl_k3 = 0.0011–0.0160`) keeps specialist checkpoints inside a locally linear loss basin, `TR-09` averaged two `Zero-Delta` trunks (`r12` + `r18`, `50 / 50`) to produce **`merged_r12_r18_linear`: `61 / 96` (`63.54%`, `+9.38 pp` vs. prior `52 / 96` record, `p = 0.0117`, `records 40 / 40 = 100.0%`)**, beating 3-way TIES (`53 / 96`) with zero extra training steps.

### Layer 3 — One-Way Forward Branching From the `Zero-Delta` Text Trunk

A central question for single-GPU multimodal scaling is whether a text-only RLVR trunk should be initialized independently from a vision specialist or branched *forward* into vision. `TR-18` and `TR-19` resolved this causally across `48` paired high-resolution engineering-drawing rollouts (`mme_4k`, `seed = 20263024`, `100%` real `0 B`-EXIF pixels):

| Stage (Paired `mme_4k`, `48` Rollouts, `seed = 20263024`) | Pass Rate | Execution / Termination | Precision When Written | Delta vs. Raw Base | Exact McNemar `p` |
|---|---:|---|---:|---:|---:|
| **1. Raw Untouched Base** (`zero_lora_verified = true`, `TR-19`) | `15 / 48` (`31.25%`) | `15 / 48` wrote `answer.txt` (`6.69` turns) | **`15 / 15` (`100.0%`)** | — | — |
| **2. Pure Text-RLVR Trunk Zero-Shot** (`merged_r12_r18_linear`, `TR-18, 19`) | `34 / 48` (`70.83%`) | `35 / 48` wrote `answer.txt` (`0` vision steps) | `34 / 35` (`97.14%`) | **`+39.58 pp`** | **`0.000546`** |
| **3. `r24` VLM `Dr. GRPO` Specialist** (`24` steps, `+71` vision LoRA, `23.27 CU`, `TR-18, 19`) | **`43 / 48` (`89.58%`)** | `43 / 48` wrote `answer.txt` (`view_image 58.3%`) | `43 / 43` (`100.0%`) | **`+58.33 pp`** | **`5.774e-8`** |
| **4. `DESA` Multimodal Cartridge** (`merged_multimodal_desa`, `0` retrain steps, `TR-18, 19`) | **`43 / 48` (`89.58%`)** | `48 / 48` clean `finish` (`4.69` mean turns) | — | **`+58.33 pp`** | **`5.774e-8`** |

Forensic trace inspection uncovered the exact transfer mechanism: raw `Inkling-2-Mini-Base` already possessed strong frozen vision perception (`15 / 15 = 100.0%` precision whenever it wrote `answer.txt`, and `9 / 33 = 27.27%` of failed rollouts literally OCR'd the exact ground-truth numeric answer inside `<think>` text), yet **`33 / 33` (`100.0%`) of failures never emitted `write_file("answer.txt")`** (`20` looped `view_image` to `max_turns`). Pure text RLVR transferred executive termination discipline across modalities—accounting for **`67.9%`** of the entire climb before `r24` vision-connector `Dr. GRPO` (`24` steps, `23.27 CU`) spontaneously unlocked `view_image` (`0.0% → 58.33%`) and `run_python` (`0.0% → 14.58%`) with zero visual tool demonstrations (`+18.75 pp` to `43 / 48`, `p = 0.0225`).

### Layer 4 — Post-Training DESA Spectral Merging Into Ideal Self-Contained Cartridges

Once specialist branches are trained off the `Zero-Delta` trunk, **Layer 4** uses zero-retrain spectral merging **inside compatible capability clusters** to forge a superior self-contained cartridge without extra GPU training.

In `TR-18`, we evaluated **DESA** (*Delivered-Energy Spectral Allocation*, Zhao et al., `arXiv:2612.39741v2`, ICLR 2027) head-to-head against standard `50 / 50` linear averaging when fusing `merged_r12_r18_linear` and the `r24` VLM specialist (`167 / 167` modules active, `142 / 142` vision-connector LoRA tensors preserved `100%` bit-identical, `beta = 0.5`, `retention_floors = [0.5, 0.25]`, `mean_retained_energy = 0.8921`, pruning the bottom `10.8%` spectral noise tail):

- **Linear `50 / 50` Averaging (`45 / 67 = 67.16%`):** Diluted vision down to `40 / 48` (`83.33%`, losing `p < 0.05` significance vs. zero-shot, `p = 0.2863` n.s.) and scored `5 / 19` (`26.32%`) on the 3-probe readiness battery (`probes_v2`).
- **DESA Spectral Merge (`52 / 67 = 77.61%`):** Preserved **`43 / 48` (`89.58%`, `0.00 pp` vision loss vs. pure `r24`, `p = 0.0490` vs. trunk, `12 / 12 = 100.0%` CAD steel PCB, `48 / 48` clean `finish`)**, vaulted `probes_v2` to an **all-time Julie readiness high of `9 / 19` (`47.37%`, `+6 / 19` over untouched trunk `3 / 19`)**, and—in `TR-19`—retained `formal_math` at `6 / 24` (`25.00%`, `p = 0.4531` n.s., with `2` DESA-only wins), outperforming every prior static merge (`E2` `4 / 24`, `E3` `2 / 24`, `slot 55 O-LoRA` `1 / 24`).

### Layer 5 — `dynamic_top_1` Cartridge Routing Directly Onto Frozen Raw Base

If DESA works so well inside a compatible cluster, why not merge *every* specialist into one monolithic universal adapter? Across `TR-13`–`TR-19`, we empirically falsified universal static superposition via **three distinct physical and behavioral walls**:

1. **Weight-Space Collinearity Wall (`TR-13`):** Unregularized RLVR branches collapse onto nearly identical directions (`|cos| = 0.9918 → 0.9965` at `N = 5`, child-to-trunk `0.999937`), causing `orthogonal_svd` retention to decay (`56.3% → 23.8%`) and `linear_1_over_n` dilution (`52.08%`) to lose to `dynamic_top_1` (`56.25%`).
2. **Intrinsic Looped-Attention Activation Interference & Top-8 Router Cliff (`TR-14`, `15`, `16`):** Enforcing `O-LoRA` orthogonality crushed weight cosine overlap **`269,500×`** (`0.999937 → 3.71e-6`, `100.00%` orthogonal retention in `TR-14`), and exact rank-32 `direct_sum_r32` beat `50 / 50` averaging by `+36.46 pp` (`50 / 96` vs. `15 / 96`, `p = 7.88e-8`). Yet in a strictly unconfounded `Zero-Delta` replication (`TR-16`, `dW_cos = 6.0e-6`, a **`166,656×`** drop, `3.17%` Frobenius norm, `467 / 467` audited traces), static `W + ΔW_trunk + ΔW_spec` **still dropped `-14.58 pp` one-sided (`61 / 96 → 47 / 96`, `+0 / -14`, `p = 0.000122`; `formal_math 9 / 24 → 1 / 24`, `p = 0.0078`)** because orthogonal weight deltas still interact nonlinearly across `3` recurrent attention folds. Similarly, freezing all `192` trunk LoRA tensors and training only `12.0 KB` (`3,072` fp32 MoE router biases, `TR-15`) doubled Probe 1 (`1 / 6 → 2 / 6`) and wiped phantom `<tool_call>` emissions (`50.0% → 0.0%`), yet discrete top-8 expert boundary crossings still tipped `formal_math` (`9 / 24 → 2 / 24`, `p = 0.0391`).
3. **Cross-Regime Behavioral Reflex Conflict (`TR-19`):** Even with DESA's superior spectral preservation (`formal_math` `p = 0.4531` n.s., `cyber_proto` `p = 0.2500` n.s.), unrouted `merged_multimodal_desa` dropped `eval_holdout_r10_600` from `61 / 96 → 37 / 96` (`-25.00 pp`, `p = 3.032e-6`) because **`records` fell `40 / 40 → 22 / 40` (`p = 7.629e-6`)**: `22 / 22` (`100.0%`) of passes called `run_python`, `0 / 14` passed without it, and **`14 / 18` (`77.78%`) of misses skipped `run_python` completely**. The exact same tool-attenuation shift that lifted 3-probe readiness (`probes_v2`) to `9 / 19` and gave `48 / 48` clean `finish` on `mme_4k` directly opposes mandatory Python execution on multi-file spreadsheets.

**The Locked Serving Invariant:** Keep **one frozen untouched raw base model** (`thinkingmachines/Inkling-2-Mini-Base`, `zero_base_merge_drift = true`) resident in VRAM, and slot **exactly one self-contained `Zero-Delta` cartridge** (`24.8 MB` for `96`-module text cartridges; `167` modules for multimodal DESA) per request directly onto raw base weights via **`dynamic_top_1` routing**—never stacking two LoRAs simultaneously across conflicting regimes. Blind prompt-only `dynamic_top_1` routing verified **`44 / 44` (`100.0%`)** in `TR-16` and **`68 / 68` (`100.0%`)** in `TR-17`, locking **exact `0.00 pp` trunk forgetting**.

---

## 3. Complete Empirical Falsification Ledger

Every layer in this architecture exists because its simpler alternative was tested under paired controls and falsified:

| Naive Hypothesis Tested | Source Report | Empirical Failure Mechanism | Architectural Layer Forced |
|---|---|---|---|
| Model judges reliably enforce process rules | [EFM-TR-06](./06-procedural-grading-study.pdf) | Open-weight `Qwen3-VL-32B` accepted `117 / 120` (`8B` `80 / 120`); hosted `gemini-3.8-flash` abstained `10.6%` (`>1,000×` slower) vs. `720 / 720` Rust agreement | **Layer 1:** Compiled zero-dep Rust & Lean 4 verifiers (`$0.00` judge API cost) |
| Serving engines load all trained LoRA tensors by default | [EFM-TR-04](./04-project-laura-vision-tower-lora-disentanglement.md) | Missing vLLM flag silently dropped `192` ViT MLP LoRA tensors, hiding `+24.2 pp` (`p = 2.2 × 10⁻¹⁹`) | **Layer 1:** Mandatory live serving-parity gate (`0.00e+00` in-process) |
| Expanding looped shared LoRA rank (`r=16→40`) fixes drift | [EFM-TR-07](./07-per-fold-delta-lora-looped-transformers.md) | Exact `11.70M`-param control gave `+0.00 pp` (`46 / 96`); fold deltas cut KL `10.1×`, unbolting lifted `+7.29 pp` | **Layer 2:** Disposable `Per-Fold Delta` training wheels → `Zero-Delta` inference |
| Fixed PTC scaffolding helps inside `4,096`-token RLVR | [EFM-TR-08](./08-programmatic-tool-calling-4k-context-cliff.md) | `5.0×` `context_limit` explosion (`4 / 96 → 20 / 96`) at `3.16%` adoption (`AB_REJECTED`) | **Layer 2:** Strict prompt-tax accounting & opt-in Gate 4 rollback |
| Online RLVR discovers multi-step Python use from `0%` | [EFM-TR-17](./17-clean-room-python-rft-4-realm-discovery-quartet-rlvr.md) | Direct online RLVR stalled at `0.57%` `run_python` (`p = 0.6076`) | **Layer 2:** `88`-step clean-room Rust-oracle Python RFT (`0% → 93.2%`) |
| Partial rewards stabilize zero-pass multi-turn RLVR | [EFM-TR-18](./18-phase-c-vlm-dr-grpo-desa-spectral-multimodal-merge.md) | `3` losing `0.3` partial rewards threatened gradient corruption at `0 / 32` online `Dr. GRPO` rollouts (`0 / 56` holdout) | **Layer 2:** Strict binary rewards + Poisoned-Contrast Guard + early stop |
| Static linear/SVD averaging scales cleanly to `N = 5` | [EFM-TR-13](./13-multi-expert-lora-cosine-wall-top1-routing.md) | Branches collapse to `\|cos\| = 0.9965`; retention drops `56.3% → 23.8%` | **Layer 4/5:** Spectral cartridge merging inside clusters, routing across them |
| Weight-space `O-LoRA` orthogonality prevents forgetting | [EFM-TR-14](./14-olora-weight-orthogonality-activation-interference.md), [TR-16](./16-intrinsic-looped-attention-interference-blind-top1-routing-egraph.md) | Even at `dW_cos = 6.0e-6` (`166,656×` drop in `TR-16`; `3.71e-6` / `269,500×` in `TR-14`) & `0` confounds, `direct_sum` dropped `-14.58 pp` (`p = 0.000122`) | **Layer 5:** Never stack two LoRAs across looped attention at inference |
| Freezing trunk LoRA and tuning `12 KB` MoE biases is safe | [EFM-TR-15](./15-12kb-moe-router-bias-switchboard-top8-cliff.md) | Discrete top-8 expert flips tipped `formal_math` (`9 / 24 → 2 / 24`, `p = 0.0391`, `AB_REJECTED`) | **Layer 5:** Preserve untouched trunk routing inside each cartridge |
| Linear `50/50` averaging preserves multimodal VLM gains | [EFM-TR-18](./18-phase-c-vlm-dr-grpo-desa-spectral-multimodal-merge.md) | Linear dropped `mme_4k` to `40 / 48` (n.s.) and `probes_v2` to `5 / 19` (`45 / 67`) | **Layer 4:** Zero-retrain `DESA` spectral merging (`52 / 67`, `0.00 pp` vision loss) |
| Unrouted DESA unifies vision and spreadsheet Python | [EFM-TR-19](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md) | Unrouted DESA attenuated `run_python` (`14 / 18` misses), dropping `records` `40 / 40 → 22 / 40` (`p = 7.629e-6`) | **Layer 5:** `dynamic_top_1` routing onto frozen raw base (`0.00 pp` forgetting) |

---

## 4. Verified Production Cartridge Roster & Single-GPU Compute Economics

All three reigning sovereign Julie cartridges run over **one frozen untouched `Inkling-2-Mini-Base` checkpoint** (`0` RLHF, `0` chat SFT, `0` closed-model teacher tokens, `0` external synthesis LLM API calls, `$0.00` per-rollout judge API cost) on a single `96 GB` Blackwell GPU:

| Routed Cartridge (`Zero-Delta`, Slotted Onto Raw Base) | Target Domain Regime | Primary Unseen Holdout Score | Auxiliary Verified Metrics | Origin & Verification |
|---|---|---|---|---|
| **Slot A — `merged_r12_r18_linear`** (`96` modules, `23.68 MiB` / `24.8 MB`) | Enterprise records, formal Lean 4 proofs, cyber safety protocols | **`61 / 96` (`63.54%`)** on `eval_holdout_r10_600` (`+9.38 pp` vs. prior `52 / 96` record, `p = 0.0117`) | `records 40 / 40 (100.0%)`, `cyber_proto 12 / 32`, `formal_math 9 / 24`, zero-shot `mme_4k 34 / 48` | [EFM-TR-07](./07-per-fold-delta-lora-looped-transformers.md), [TR-09](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md) |
| **Slot B — `step3b_grpo_adapter`** (`96` text modules) | 44-family 4-Realm scientific discovery (`Micro` / `Meso` / `Macro` / `Bio`) | **`97 / 176` (`55.11%`)** on scrubbed 4-Realm Quartet (`+14.20 pp`, `p = 0.001868`) | `run_python 89.2%` (`0.0% → 93.18%` via RFT), Quantum `3.75×`, `0 / 11` all-fail on `bio` & `meso`, `68 / 68` blind routing | [EFM-TR-11](./11-as-below-so-between-so-above-33-rust-24-lean4.md), [TR-12](./12-biology-neural-dynamics-mind-11-rust-8-lean4.md), [TR-17](./17-clean-room-python-rft-4-realm-discovery-quartet-rlvr.md) |
| **Slot C — `merged_multimodal_desa`** (`167` modules, `142 / 142` vision-connector tensors intact) | High-res synthetic engineering drawings (`mme_4k`, `1920×1280`) & 3-probe readiness (`probes_v2`) | **`43 / 48` (`89.58%`)** on `mme_4k` (`+58.33 pp` vs. raw base, `p = 5.774e-8`, `0.00 pp` vision loss) | `12 / 12 (100%)` CAD steel PCB, `48 / 48` clean `finish`, all-time Julie `probes_v2` **`9 / 19` (`47.37%`)**, `formal_math 6 / 24` | [EFM-TR-18](./18-phase-c-vlm-dr-grpo-desa-spectral-multimodal-merge.md), [TR-19](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md) |

- **Custody & Audit Invariant:** Every reported pass across `TR-05` and `TR-07`–`19` passed `100%` raw-trace forensic auditing (`0` `sorryAx` passes, `0` custom axioms, `0` spec-holes, `0` form faults, `0` NaNs) with SHA-256 hash-chained ledgers and strict disjoint seed isolation (`INTERNAL_RL_POOL` never overlaps public storefront benchmarks).
- **Single-GPU Compute Footprint:** Full specialist bursts routinely complete in `20–45` Colab compute units on one `96 GB` GPU (`20.58 CU` on `24 GB` L4 in `TR-05`; `34.32 CU` in `TR-15`; `45.42 CU` in `TR-16`; `23.27 CU` for `r24` VLM `Dr. GRPO` in `TR-18`; `27.14 CU` for the `144`-rollout `TR-19` attribution burst).

---

## 5. Relationship to Prior Art, Attribution, and Scope Boundaries

To keep this systems synthesis strictly grounded and reproducible:

- **Explicit Prior-Art Credit:** Dynamic per-request adapter hot-swapping onto a frozen base is established serving art (`S-LoRA`, Sheng et al., 2023; `Punica`, Chen et al., MLSys 2024; `LoRAHub`, Huang et al., 2023; Apple on-device adapters, 2024; `Arrow`/`MOLE`, 2024; parameter-free subspace routing, 2026). Similarly, `Dr. GRPO` (Liu et al., 2025), `O-LoRA` (Wang et al., 2023), `TIES-Merging` (Yadav et al., 2023), and **DESA** (Zhao et al., `arXiv:2612.39741v2`, ICLR 2027) are external methods whose algorithms we evaluated empirically under single-GPU looped-MoE RLVR rather than invented.
- **Co-Authored Foundational Studies:** Within the 19-report series, [EFM-TR-02](./02-no-planted-traps-4k-schematics.md) and [EFM-TR-05](./05-single-gpu-formal-proof-rlvr.md) were co-authored with Brian (`brian1001-work`), and [EFM-TR-04](./04-project-laura-vision-tower-lora-disentanglement.md) and [EFM-TR-06](./06-procedural-grading-study.pdf) were led by Brian Kam.
- **Exact Scope Boundaries:**
  1. **Architecture Specificity:** `Per-Fold Delta` stabilization (`TR-07`) and looped-attention activation interference (`TR-16`) were measured on native 3-loop `Inkling-2-Mini-Base` (`128`-expert top-8 MoE); non-looped dense transformers may tolerate wider static merges before hitting activation interference, though behavioral tool-reflex conflicts (`TR-19`) remain architecture-agnostic.
  2. **Router Generalization Frontier:** Verified `100.0%` blind routing (`44 / 44` in `TR-16`, `68 / 68` in `TR-17`) used deterministic prompt/domain classifiers across well-separated specialist suites; extending Layer 5 to open-ended ambiguous queries where multiple regimes overlap in a single prompt motivates parameter-free subspace routing and hierarchical cartridge selection as future work.
  3. **When Static Merging Still Applies:** Layer 4 (`DESA`) and low-KL `50 / 50` linear breeding (`TR-09`) remain strictly superior *inside* compatible tool regimes (`r12 + r18` → `61 / 96`; `trunk + r24` → `52 / 67`); Layer 5 routing is specifically required *across* incompatible tool or looped-attention regimes.

---

## 6. Complete Archived Citation Index (`EFM-TR-01`–`EFM-TR-19`)

| ID | Title (Abbreviated) | Archival DOI / Link |
|---|---|---|
| **EFM-TR-01** | Zero Gradient at the Frontier (`764` tasks, `9` worlds) | [10.5281/zenodo.25817822](https://doi.org/10.5281/zenodo.25817822) · [MD](./01-zero-gradient-at-the-frontier.md) |
| **EFM-TR-02** | No Planted Traps: Frontier VLMs on 4K Schematics *(with `brian1001-work`)* | [MD](./02-no-planted-traps-4k-schematics.md) · [PDF](./02-no-planted-traps-4k-schematics.pdf) |
| **EFM-TR-03** | Domains Are Dead: Generalist Reasoning Stack (`1,000` episodes, `ρ = 0.89`) | [10.5281/zenodo.25817829](https://doi.org/10.5281/zenodo.25817829) · [MD](./03-domains-are-dead-generalist-reasoning-stack.md) |
| **EFM-TR-04** | Project Laura: Cross-Engine Vision-Tower LoRA Disentanglement *(led by Brian Kam)* | [MD](./04-project-laura-vision-tower-lora-disentanglement.md) · [PDF](./04-project-laura-vision-tower-lora-disentanglement.pdf) |
| **EFM-TR-05** | Single-GPU Formal Proof RLVR (`efmc` `24.8×`, `0/80→61/80`) *(with `brian1001-work`)* | [MD](./05-single-gpu-formal-proof-rlvr.md) · [PDF](./05-single-gpu-formal-proof-rlvr.pdf) |
| **EFM-TR-06** | Can LLM Graders Enforce Procedural Requirements? (`720` traces) *(led by Brian Kam)* | [PDF](./06-procedural-grading-study.pdf) |
| **EFM-TR-07** | Per-Fold Delta LoRA Training Wheels & `Zero-Delta` Removal (`v1.1`) | [10.5281/zenodo.25840747](https://doi.org/10.5281/zenodo.25840747) · [MD](./07-per-fold-delta-lora-looped-transformers.md) |
| **EFM-TR-08** | Why Programmatic Tool Calling Failed in Single-GPU 4K RLVR | [10.5281/zenodo.25817833](https://doi.org/10.5281/zenodo.25817833) · [MD](./08-programmatic-tool-calling-4k-context-cliff.md) |
| **EFM-TR-09** | Low-KL Procedural RLVR & Linear Weight Breeding (`61 / 96`) | [10.5281/zenodo.25817835](https://doi.org/10.5281/zenodo.25817835) · [MD](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md) |
| **EFM-TR-10** | Desktop Discovery Forge: Bell, Ramsey, Turán, Erdős & `ONE` | [10.5281/zenodo.25817841](https://doi.org/10.5281/zenodo.25817841) · [MD](./10-desktop-discovery-forge-reversible-qca-bell-one.md) |
| **EFM-TR-11** | As Below, So Between, So Above (`33` Rust + `24` Lean 4.37.1) | [10.5281/zenodo.25817843](https://doi.org/10.5281/zenodo.25817843) · [MD](./11-as-below-so-between-so-above-33-rust-24-lean4.md) |
| **EFM-TR-12** | Biology & Brain Realm 4 (`11` Rust + `8` Lean / `81` Theorems) | [10.5281/zenodo.25817845](https://doi.org/10.5281/zenodo.25817845) · [MD](./12-biology-neural-dynamics-mind-11-rust-8-lean4.md) |
| **EFM-TR-13** | Multi-Expert LoRA Cosine Wall (`0.9965`) & Top-1 Routing (`v1.1`) | [10.5281/zenodo.25840751](https://doi.org/10.5281/zenodo.25840751) · [MD](./13-multi-expert-lora-cosine-wall-top1-routing.md) |
| **EFM-TR-14** | `O-LoRA` `269,500×` Orthogonality vs. Activation Interference | [10.5281/zenodo.25817850](https://doi.org/10.5281/zenodo.25817850) · [MD](./14-olora-weight-orthogonality-activation-interference.md) |
| **EFM-TR-15** | `12 KB` MoE Router-Bias Switchboard & Top-8 Boundary Cliff | [10.5281/zenodo.25817852](https://doi.org/10.5281/zenodo.25817852) · [MD](./15-12kb-moe-router-bias-switchboard-top8-cliff.md) |
| **EFM-TR-16** | Intrinsic Looped-Attention Interference & `100%` Blind Routing | [10.5281/zenodo.25817856](https://doi.org/10.5281/zenodo.25817856) · [MD](./16-intrinsic-looped-attention-interference-blind-top1-routing-egraph.md) |
| **EFM-TR-17** | Clean-Room Python RFT (`0%→93.2%`) & 4-Realm Quartet (`97/176`, `v1.1`) | [10.5281/zenodo.25823291](https://doi.org/10.5281/zenodo.25823291) · [MD](./17-clean-room-python-rft-4-realm-discovery-quartet-rlvr.md) |
| **EFM-TR-18** | Phase C VLM `Dr. GRPO` (`89.58%`) & `DESA` Spectral Merge (`v1.1`) | [10.5281/zenodo.25823439](https://doi.org/10.5281/zenodo.25823439) · [MD](./18-phase-c-vlm-dr-grpo-desa-spectral-multimodal-merge.md) |
| **EFM-TR-19** | Asymmetric Cross-Modal Transfer (`+39.58 pp`) & `DESA` Tool Attenuation | [10.5281/zenodo.25823947](https://doi.org/10.5281/zenodo.25823947) · [MD](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md) |

---

*English for Machines — Be the tide. Raise all intelligence.*
