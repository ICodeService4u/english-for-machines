# Unlocking Single-GPU Multimodal RLVR and Zero-Loss Spectral Merging: r23 Early-Stop Diagnostics, r24 Engineering-Drawing Dr. GRPO (+18.75 pp to 89.58%), and DESA Outperforming Linear Averaging on Both Vision and Text Readiness

**Technical Report EFM-TR-18** · **English for Machines (Julie Sovereign RLVR Lineage)**  
**Date:** December 30, 2026  
**Author:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`), English for Machines  
**Zenodo DOI:** [`10.5281/zenodo.25823439`](https://doi.org/10.5281/zenodo.25823439) *(v1.1; Concept DOI: `10.5281/zenodo.25820956`)*  
**Companion Reports:** [EFM-TR-02](./02-no-planted-traps-4k-schematics.md) · [EFM-TR-04](./04-project-laura-vision-tower-lora-disentanglement.md) · [EFM-TR-09](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md) · [EFM-TR-13](./13-multi-expert-lora-cosine-wall-top1-routing.md) · [EFM-TR-16](./16-intrinsic-looped-attention-interference-blind-top1-routing-egraph.md) · [EFM-TR-17](./17-clean-room-python-rft-4-realm-discovery-quartet-rlvr.md) · [EFM-TR-19](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md)  
**Artifacts & Reproducibility:** [Storefront & Open Benchmarks](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./18-phase-c-vlm-dr-grpo-desa-spectral-multimodal-merge.pdf)

---

## Abstract

Extending single-GPU sovereign RLVR from text to high-resolution visual reasoning requires solving three distinct engineering bottlenecks: (1) feeding real image pixels into native VLM encoders with unmerged vision-connector LoRA inside a strict `4,096`-token budget (`zero_base_merge_drift = true`, `EFM-TR-04` parity), (2) avoiding wasted GPU cycles and reward poisoning on zero-pass interactive domains, and (3) unifying the resulting multimodal specialist with an established text-reasoning trunk without losing visual accuracy or text readiness.

In **Phase C (`SIM-0031`)** on `thinkingmachines/Inkling-2-Mini-Base` (single Colab `G4` Blackwell `96 GB`, `100%` clean-room procedural synthesis inside `INTERNAL_RL_POOL`, **zero external LLM API calls, zero closed-model teacher distillation, `$0.00` per-rollout judge API cost** via compiled zero-dependency Rust verifiers), we wired real `pixel_values` and `71` vision-connector LoRA modules (`96 → 167` active modules), ran `r23` (`games` + `schematics_2d`) and `r24` (`mme_4k` synthetic `1920×1280` engineering drawings, `0 B` EXIF, zero text leak), and ran a head-to-head zero-retrain Gate 4 A/B comparing **Linear Merging (`alpha = 0.50`)** against **DESA** (*Delivered-Energy Spectral Allocation*, Zhao et al., `arXiv:2612.39741v2`, ICLR 2027). Auditing **`100%` of all `470` raw Phase C traces** (`0` `sorryAx`, `0` custom axioms, `0` spec-holes, `0` form faults, `0` NaNs), we report **three primary findings and two explicitly scoped follow-up hypotheses**:

1. **Honest `r23` Early-Stop & Poisoned-Contrast Guard (`0/56` Zero-Shot & Post-RFT, Stopped at Step `8/24`):** On multi-turn `r23` (`games` + `schematics_2d`), both zero-shot (`0/56`) and 56-step VLM RFT (`loss 0.4577 → 0.1676`, `0/56`) remained at zero strict passes; online `Dr. GRPO` triggered our pre-committed Step 8 early-stop gate (`opt_step = 0`, `0/32` strict passes). Three partial game rewards (`0.3`) were cleanly blocked by our RLVR engine's **Poisoned-Contrast Guard** (`skipped_poisoned_contrast = true`), preventing updates on losing trajectories, while `schematics_2d` revealed a canonical asset-stem normalization gap fixed in our compiled Rust verifier (`15/15` Rust tests PASS).
2. **`r24` Strict-Binary `Dr. GRPO` Lifts High-Res Engineering Drawings `+18.75 pp` to `89.58%` (`p = 0.0225`) in `23.27 CU`:** Initializing `r24` from untouched text trunk `merged_r12_r18_linear` expanded to `167` modules (`+71` vision-connector layers), unseen `mme_4k` holdout accuracy (`12` tasks × `k = 4` = `48` rollouts, `seed = 20263024`, `100%` real vision pixels) climbed from **`34 / 48 (70.83%)`** zero-shot (`0.0%` `view_image`, `0.0%` `run_python`) to **`43 / 48 (89.58%, +9/48 = +18.75 pp`, `11` gained vs. `2` lost, exact two-sided McNemar `p = 0.022461`)** in just `24` steps (`opt_step = 7`, `kl_k3 = 0.029026 < 0.05`, `DiGPro` ON, `71/71` vision-connector layers trained at `Frob = 0.022675`, text `cos = 0.999985` / `0.553%` shift)—spontaneously unlocking **`view_image` (`0.0% → 58.33%`)** and **`run_python` (`0.0% → 14.58%`)** from strict binary reward alone.
3. **DESA Spectral Merge Beats Linear Averaging on Both Vision (`43/48` vs. `40/48`) and Text Readiness (`9/19` All-Time High vs. `5/19`):** Merging the exact same two parents (`merged_r12_r18_linear` + `r24` specialist, `142/142` vision-connector tensors preserved `100%` bit-identical, `0` extra training steps), **DESA** (`beta = 0.5`, `retention_floors = [0.5, 0.25]`, `mean_retained_energy = 0.892127`) scored **`43 / 48 (89.58%)`** on unseen `mme_4k` (**`0.00 pp` vision loss** vs. pure `r24`, `p = 1.0000`; **`+9/48`** vs. zero-shot, exact McNemar **`p = 0.049042`**; `mme_cad_steel_pcb 12/12 = 100.0%`; `48/48` clean `finish`) **AND** set an **all-time Julie `probes_v2` record of `9 / 19 (47.37%)`** (`+4/19 = +21.05 pp` over Linear `5/19` and `+6/19 = +31.58 pp` over untouched trunk `3/19`). Combined paired A/B: **DESA `52 / 67 (77.61%)` vs. Linear `45 / 67 (67.16%, +10.45 pp)`**.

> **Promotion Scope & Follow-Up Attribution ([EFM-TR-19](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md)):** `merged_multimodal_desa.tar.gz` is promoted as Julie's reigning **routed Phase C multimodal VLM champion** (`dynamic_top_1`), while untouched `merged_r12_r18_linear` (`61/96 = 63.54%`) stays vaulted for core text/proof routing. Because [EFM-TR-14](./14-olora-weight-orthogonality-activation-interference.md)–[EFM-TR-16](./16-intrinsic-looped-attention-interference-blind-top1-routing-egraph.md) showed that `probes_v2` gains do not automatically imply `0.00 pp` forgetting on text/proof holdouts, our companion report ([EFM-TR-19](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md)) directly evaluates unrouted DESA on `eval_holdout_r10_600` (`37/96`, isolating `run_python` attenuation) and raw untouched `Inkling-2-Mini-Base` on `mme_4k` (`15/48`).

---

## 1. Real-Pixel VLM Preflight, `r23` Early-Stop Diagnosis, and Poisoned-Contrast Guard

- **Multimodal Pipeline & Context Preflight:** Wired `AutoProcessor` + genuine `pixel_values` into `Inkling-2-Mini-Base` with unmerged `enable_tower_connector_lora = true` (`96 → 167` LoRA modules; `71` vision-connector layers / `142` tensors; `zero_base_merge_drift = true`). Disjoint `INTERNAL_RL_POOL` splits (`r23`: `84` train / `14` holdout; `r24`: `64` train / `12` holdout; `0 B` EXIF JPEGs, zero text-prompt leak) passed strict `4,096`-token budget verification (`schematics_2d`: `1,658–1,665` tokens / `2,431–2,438` headroom; `mme_4k`: `961` tokens / `3,135` headroom).
- **Honest `r23` Negative Result (`games` + `schematics_2d`):**
  - Zero-shot holdout (`56` rollouts): `0 / 56` (`0.0%`).
  - Clean-room 56-step VLM RFT (`loss 0.4577 → 0.1676`, `0` NaNs): post-RFT holdout remained `0 / 56` (`0.0%`).
  - Online `Dr. GRPO` hit our pre-committed Step 8 early-stop gate (`opt_step = 0`, `zero_grad_streak = 8`, `0/32` strict passes):
    - `schematics_2d` earned `r_sub = 0.3333` on multiple rollouts, but `r_visual = 0.0` (`view_image_rate = 0.0`) cleanly gated `reward_partial = 0.0`. Forensic inspection also caught a canonical asset-stem mismatch on `read_doc`/`view_image`, fixed in our sandbox and compiled Rust verifier (`15/15` Rust tests PASS).
    - `games` (`game_parking` Step 5: `mean_reward = 0.075, std = 0.129904`, `34` legal moves; `game_upstream` Step 7: `mean_reward = 0.15, std = 0.15`; non-VLM `with_vision_pixels_rate = 0.0`) fired `3/32` partial rewards (`0.3`), but `strict_binary_pass_rate = 0.0`. Our RLVR engine's **Poisoned-Contrast Guard** (`skipped_poisoned_contrast = true`) rightly blocked gradient updates on losing trajectories.
  - Terminating `r23` at Step 8 saved compute and fast-forwarded the same warm `G4` Blackwell directly into `r24`.

---

## 2. `r24` High-Resolution Engineering Drawings (`mme_4k`): `+18.75 pp` Strict-Binary `Dr. GRPO` Lift

- **Training Telemetry (`24/24` Steps, `23.27 CU`):** Strict binary reward (`shaped_reward = false`), `kl_coef = 0.0`, `dropout = 0.0`, `DiGPro` ON, `opt_step = 7`, `14/24 (58.33%)` active groups, `71/96 (73.96%)` clean train passes, `last_kl_k3 = 0.029026 < 0.05`, live serving parity **`PASS`**, `0` NaNs/OOMs/spec-holes/form-faults. All **`71/71` vision-connector layers** adapted cleanly (`vision_connector_dw_frobenius = 0.022675`), while all **`96/96` text layers** stayed tightly anchored (`global_dw_cosine = 0.999985`, `relative_dw_shift = 0.553%`).

| Arm (`12` Unseen `mme_4k` Tasks × `k = 4` = `48` Rollouts, `seed = 20263024`) | Overall (`48`) | 95% Wilson CI | `aec_bim` (`12`) | `cad_steel_pcb` (`12`) | `geospatial_civil` (`12`) | `industrial_marine` (`12`) | `view_image` / `run_python` | Exact McNemar vs. Zero-Shot |
|---|---:|---|---:|---:|---:|---:|---:|---|
| **Zero-Shot Trunk** (`merged_r12_r18_linear`, `100%` pixels) | `34 / 48` (`70.83%`) | `[56.82%, 81.76%]` | `7 / 12` | `8 / 12` | `8 / 12` | `11 / 12` | `0.0%` / `0.0%` | Baseline |
| **`r24` Binary `Dr. GRPO` Specialist** (`24` steps, `23.27 CU`) | **`43 / 48` (`89.58%`)** | `[77.83%, 95.47%]` | **`11 / 12`** | `10 / 12` | **`11 / 12`** | `11 / 12` | **`58.33%`** / **`14.58%`** | **`+18.75 pp`** (`+11 / -2`, **`p = 0.022461`**) |

Without any supervised tool demonstrations on `mme_4k`, strict binary RLVR alone taught Julie to inspect engineering plates visually (**`view_image`: `0.0% → 58.33%`**) and check calculations in Python (**`run_python`: `0.0% → 14.58%`**), lifting unseen holdout accuracy from `70.83% → 89.58%` (`p = 0.0225`).

---

## 3. Head-to-Head Gate 4 Multimodal Merge A/B: Linear Averaging vs. DESA Spectral Merge

We merged the exact same two parent checkpoints (`merged_r12_r18_linear` text trunk + `r24` VLM specialist) with `0` additional GPU training steps, preserving all **`142/142` vision-connector LoRA tensors `100%` bit-identical** (`167/167` modules active, `zero_base_merge_drift = true`, live serving parity **`PASS`**):

- **Control — Linear Merge (`alpha = 0.50`):** Uniformly averages `0.5 · dW_trunk + 0.5 · dW_r24` across the `96` shared text LoRA matrices.
- **Candidate — DESA (*Delivered-Energy Spectral Allocation*, `arXiv:2612.39741v2`, `beta = 0.5`, `retention_floors = [0.5, 0.25]`, `restore_total_norm = True`):** Projects shared text deltas into a symmetric polar spectral frame, solves exact closed-form generalized-KL simplex energy reallocation under retention floors (`mean_retained_energy = 0.892127`, truncating the bottom `10.8%` spectral tail), and restores total norm (`base_diff = 0.00e+00`, `on_diff = 0.00e+00`, `divergence = 2.81e+00`).

| Checkpoint (`167/167` Modules, `142/142` Vision Bit-Identical) | `mme_4k` Holdout (`48`) | Vision Delta vs. `r24` | `probes_v2` Total (`19`, `T = 0`) | P1: Zero-Sys (`6`) | P2: Direct (`6`) | P3: Prove/Disprove (`7`) | Combined (`67`) |
|---|---:|---:|---:|---:|---:|---:|---:|
| Untouched Trunk (`merged_r12_r18_linear`) | `34 / 48` (`70.83%`) | `-18.75 pp` | `3 / 19` (`15.79%`) | `1 / 6` | `0 / 6` | `2 / 7` | `37 / 67` (`55.22%`) |
| Pure `r24` VLM Specialist (`Dr. GRPO`) | **`43 / 48` (`89.58%`)** | `0.00 pp` | — | — | — | — | — |
| Linear Merge (`alpha = 0.50`) | `40 / 48` (`83.33%`, `p = 0.2863` vs. ZS) | `-6.25 pp` (`-3`) | `5 / 19` (`26.32%`) | `1 / 6` | `0 / 6` | `4 / 7` | `45 / 67` (`67.16%`) |
| **DESA Spectral Merge (`beta = 0.5`)** | **`43 / 48` (`89.58%`, `p = 0.0490` vs. ZS)** | **`0.00 pp` (`p = 1.0000`)** | **`9 / 19` (`47.37%` ALL-TIME HIGH)** | **`3 / 6` (`50.0%`)** | **`2 / 6` (`33.3%`)** | **`4 / 7` (`57.1%`)** | **`52 / 67` (`77.61%`)** |

**Key A/B Takeaways:**
1. **Zero vision degradation (`0.00 pp`):** While Linear averaging lost `-3/48` (`-6.25 pp`, dropping below `p < 0.05` significance vs. zero-shot), DESA matched the pure `r24` specialist at **`43 / 48` (`89.58%`)**, swept **`mme_cad_steel_pcb` at `12 / 12` (`100.0%`)**, and finished `48 / 48` (`100.0%`) rollouts cleanly (`stop_reason = 'finish'`).
2. **All-time Julie `probes_v2` high (`9 / 19 = 47.37%`):** On the exact same two parent checkpoints with zero extra training, DESA beat Linear by **`+4/19` (`+21.05 pp`)** and beat the untouched trunk by **`+6/19` (`+31.58 pp`)**, surpassing even [EFM-TR-16](./16-intrinsic-looped-attention-interference-blind-top1-routing-egraph.md)'s prior `8/19` record (`Probe 3`: `75.0%` counterexample / `33.33%` true-proof accuracy). *(Methodological notes: the `67`-item combined column pools `48` `k = 4` vision rollouts with `19` greedy `T = 0` text probes; pure `r24` was not evaluated on `probes_v2`, so `9/19` attribution between `r24` and DESA spectral allocation is via the matched Linear vs. DESA contrast.)*

---

## 4. Forensic Audit, Cryptographic Custody & Explicit Limitations ([EFM-TR-19](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md))

- **100% Trace Audit & Custody (`470 / 470` Rollouts):** All `470` Phase C training, zero-shot, holdout, and probe traces were forensically audited with **`0`** `sorryAx` passes, **`0`** custom axiom violations, **`0`** spec-holes, **`0`** form faults, **`0`** infra errors, and **`0`** NaNs. All `96/96` `r24` 5-stage SHA-256 `stage_custody` chains + `metrics.jsonl`/`traces.jsonl` hash chains verified bit-exact against `run_attestation.sig.json` (`merkle_root` prefix `ce23de3797b75e94`), logged in our internal Self-Improvement Memory ledger (`SIM-0031`), and Colab `G4` was hard-stopped cleanly to `0.00 CU/hr`.
- **Clean-Room Economics:** `100%` clean-room procedural synthesis (**zero external LLM API calls, zero closed-model teacher distillation**) paired with compiled deterministic Rust verification (**`$0.00` per-rollout judge API cost**).
- **Explicit Limitations & Companion Follow-Up ([EFM-TR-19](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md)):** We deliberately do **not** overclaim two open questions resolved directly in companion report [EFM-TR-19](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md):
  1. **Unrouted Text/Proof Retention (`eval_holdout_r10_600`):** Across [EFM-TR-14](./14-olora-weight-orthogonality-activation-interference.md)–[EFM-TR-16](./16-intrinsic-looped-attention-interference-blind-top1-routing-egraph.md), perturbing the `61/96` trunk repeatedly lifted `probes_v2` (`5/19`, `4/19`, `8/19`) while dropping fragile `formal_math` (`9/24 → 4/24, 2/24, 1/24`). Accordingly, `merged_multimodal_desa.tar.gz` is promoted strictly as our **routed Phase C multimodal VLM champion (`dynamic_top_1`)** while core text/proof tasks stay on the untouched `61/96` trunk (see [EFM-TR-19](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md) §1 for the `37/96` unrouted test and `run_python` attenuation mechanism).
  2. **Zero-Shot Transfer Attribution (`mme_4k`):** Companion report [EFM-TR-19](./19-asymmetric-cross-modal-transfer-text-rlvr-vision-desa-tool-attenuation.md) §2 evaluates raw untouched `Inkling-2-Mini-Base` (zero LoRA) on the same `48` `mme_4k` rollouts (`15/48 = 31.25%`), cleanly isolating the `+39.58 pp` text-RLVR-to-vision transfer inside the `70.83%` (`34/48`) zero-shot baseline.

*Be the tide. Raise all intelligence.*
