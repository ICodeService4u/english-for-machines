# From 0.0% to 93.2% Tool Adoption Without a Teacher: Clean-Room Oracle Python RFT, Online Dr. GRPO on the 44-Family 4-Realm Discovery Forge Quartet, and 100% Blind Top-1 Routing

**Technical Report EFM-TR-17** · **English for Machines (Julie Sovereign RLVR Lineage)**  
**Date:** December 30, 2026  
**Author:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`), English for Machines  
**Zenodo DOI:** [`10.5281/zenodo.25823291`](https://doi.org/10.5281/zenodo.25823291) *(v1.1; Concept DOI: `10.5281/zenodo.25820954`)*  
**Companion Reports:** [EFM-TR-09](./09-low-kl-procedural-rlvr-linear-weight-breeding-julie.md) · [EFM-TR-11](./11-as-below-so-between-so-above-33-rust-24-lean4.md) · [EFM-TR-12](./12-biology-neural-dynamics-mind-11-rust-8-lean4.md) · [EFM-TR-13](./13-multi-expert-lora-cosine-wall-top1-routing.md) · [EFM-TR-16](./16-intrinsic-looped-attention-interference-blind-top1-routing-egraph.md)  
**Artifacts & Reproducibility:** [Storefront & Open Benchmarks](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./17-clean-room-python-rft-4-realm-discovery-quartet-rlvr.pdf)

---

## Abstract

In [EFM-TR-11](./11-as-below-so-between-so-above-33-rust-24-lean4.md) and [EFM-TR-12](./12-biology-neural-dynamics-mind-11-rust-8-lean4.md), we compiled the **4-Realm Discovery Forge Quartet**: `44` zero-dependency Rust scientific-discovery families spanning Quantum Mechanics (`Micro`, `11`), Condensed Matter (`Meso`, `11`), General Relativity & Astrophysics (`Macro`, `11`), and Biology & Neural Dynamics (`Bio/Mind`, `11`). Parameterizing all `44` families into fresh `INTERNAL_RL_POOL` training (`88` tasks) and unseen holdout (`44` tasks) splits (`132/132` oracle `1.000`, `nop` `0.000`) exposed a sharp cold-start failure during our first warm-start online RLVR run (**`SIM-0029`**): initialized directly off our reigning `61/96` (`63.54%`) text trunk (`merged_r12_r18_linear`), Julie entered `scientific_discovery` with a **`0.57%` `run_python` rate**, attempting computational physics by mental arithmetic and stalling at `+2.27 pp` (`67/176 → 71/176`, `p = 0.6076`), while a forensic subset audit simultaneously caught `19` subtle partial-answer formatting hints in `12/44` task prompts.

After scrubbing 100% of those prompt hints and minting a **`100%` clean-room oracle `run_python` RFT corpus** (`176` deterministic examples, `70,943` tokens, **zero closed-model teachers, zero external LLM API calls in procedural synthesis, `$0.00` per-rollout judge API cost**), we ran **Step 3b (`SIM-0030`)** on a single Colab `G4` Blackwell (`96 GB`, `Zero-Delta`, `kl_coef = 0.0`, `dropout = 0.0`): `88` steps of clean-room RFT followed by `64` steps of online strict-binary `Dr. GRPO` with Deficit Round-Robin (`DRR`) domain stratification, QR-SVD weight-space soups, and blind `dynamic_top_1` routing. We report **four verified findings**:

1. **Clean-Room Oracle RFT Unlocks `run_python` (`0.0% → 93.18%`) and Multiplies Quantum `Micro` `3.75×` (`p = 0.0119`):** On the 100% scrubbed `44`-task unseen holdout (`176` rollouts, `seed = 20262847`), the untouched `61/96` trunk scored `72 / 176 (40.91%)` at **`0.0%` `run_python`** (`micro 4/44 = 9.09%`, `0/11` active groups, `10/11` all-fail; the `+5/176` shift vs. `SIM-0029`'s `67/176` reflects `k = 4` sampling variance under rewritten hint-free prompts). Just `88` steps of clean-room Python RFT jumped unseen pass rate to **`92 / 176 (52.27%, +11.36 pp`, `39` gained vs. `19` lost, exact two-sided McNemar `p = 0.011928`)**, lifting `run_python` to **`93.18%` (`164/176`)** and multiplying `micro` **`3.75×` (`4/44 → 15/44 = 34.09%`, `+25.00 pp`)**.
2. **Online Strict-Binary `Dr. GRPO` Climbs Further to `97 / 176 (55.11%, +14.20 pp, p = 0.001868)`:** Running `64` steps of online `Dr. GRPO` (`17` optimizer steps, `53.13%` active groups, `kl_k3 = 0.004729 < 0.05`, `0` NaNs) pushed the paired unseen holdout to **`97 / 176 (55.11%)`** (`43` gained vs. `18` lost vs. zero-shot, exact McNemar **`p = 0.001868`**; `+5/176 = +2.84 pp` over post-RFT, `p = 0.5224`). Every single realm climbed monotonically (`bio 21→22→25/44`, `meso 25→28→30/44`, `macro 22→27→27/44`, `micro 4→15→15/44`), eliminating all-fail groups completely on `bio` (`0/11`) and `meso` (`0/11`) and slashing total all-fail families **`19/44 → 8/44` (`-57.9%`)**.
3. **`probes_v2` Improves `+10.53 pp` With `0%` Phantom Calls in Mode-Connected QR-SVD Soup:** Both `Step 3b-2 Dr. GRPO` and the `alpha = 0.50` rank-16 QR-SVD linear soup (`99.9991%–99.9996%` SVD energy retention, `trunk_vs_grpo` `cos = 0.995392`) scored **`5 / 19 (26.32%)`** on `probes_v2` (`+10.53 pp` over trunk `3/19 = 15.79%`, `0` regressions), doubling Probe 1 `zero_system_prompt` (`1/6 → 2/6`) and dropping Probe 2 phantom `<tool_call>` emissions from `50.0%` to `16.67%` (`Dr. GRPO`) and **`0/6 (0.0%)`** (`soup_grpo_alpha_50`).
4. **`100.0%` Blind Prompt-Only Routing (`68/68`) Guarantees `0.00 pp` Trunk Forgetting:** `LowKLLoRARouter` (`dynamic_top_1`) classified **`68 / 68 = 100.0%`** of prompts blind (`24/24` trunk holdout + `44/44` scrubbed Quartet, `0` misses), promoting `step3b_grpo_adapter` as Julie's reigning `scientific_discovery` specialist while keeping the untouched `61/96` (`63.54%`) text trunk intact (`0.00 pp` forgetting).

> **Key Takeaway:** Online RLVR cannot discover a multi-step computational tool-use habit from a near-`0%` prior (`SIM-0029`: `0.57%` `run_python`, `p = 0.6076`). A tiny, `100%` clean-room procedural Python RFT warmup (`88` steps, `0` teacher LLMs) flips the scrubbed tool prior from `0.0% → 93.2%`, after which low-KL `Dr. GRPO` (`kl_k3 = 0.0047`) climbs cleanly across all four physical and biological realms (`p = 0.001868`) with `0.00 pp` trunk forgetting behind `100%`-accurate `dynamic_top_1` routing.

---

## 1. The `SIM-0029` Diagnostic: Prompt Scrubbing and the Near-`0%` (`0.57%`) `run_python` Cold-Start Wall

Before running Step 3b, we evaluated a direct `64`-step warm-start online RLVR run (`SIM-0029`, `Zero-Delta`, `lr = 1.5e-5`, `opt_step = 11`, `last_kl_k3 = 0.003344`, `~47.31 CU`, `627/627` traces forensically audited) directly off untouched `merged_r12_r18_linear` (`61/96`).

| `SIM-0029` Diagnostic Slice (`seed = 20262847`) | Zero-Shot Trunk | Post-RLVR (`opt_step = 11`) | Delta / Exact McNemar `p` | Diagnostic Finding |
|---|---:|---:|---:|---|
| Full `44`-family Quartet (`176` rollouts) | `67 / 176` (`38.07%`) | `71 / 176` (`40.34%`) | `+2.27 pp` (`p = 0.6076` n.s.) | `run_python` frozen at **`0.57%`** (`1/176`) |
| Strictly non-leaked `32/44` subset (`128` rollouts) | `45 / 128` (`35.16%`) | `44 / 128` (`34.38%`) | `-0.78 pp` (`p = 1.0000`) | Zero real gain without Python execution |
| Partial-hint `12/44` subset (`48` rollouts) | `22 / 48` (`45.83%`) | `27 / 48` (`56.25%`) | `+10.42 pp` (`p = 0.1250`) | Caught `19` `Submit JSON:` hint tells → scrubbed clean |

**Two immediate engineering fixes followed:** (1) we scrubbed all `19` partial-answer hints from task prompt templates so 100% of `44/44` families carry zero answer leakage, and (2) we minted `176` clean-room deterministic `run_python` RFT trajectories strictly inside `INTERNAL_RL_POOL` (`200M–499M`) using our compiled Rust verification oracles (zero external LLM API calls, zero closed-model distillation).

---

## 2. Step 3b (`SIM-0030`) Experimental Protocol & Training Telemetry

- **Base & Isolation:** Initialized from untouched reigning text trunk `merged_r12_r18_linear.tar.gz` (`61/96 = 63.54%`, `Zero-Delta`, `96/96` attention LoRA modules on `thinkingmachines/Inkling-2-Mini-Base`, single Colab `G4` Blackwell `96 GB`).
- **Stage 1 — Clean-Room Oracle `run_python` RFT:** `88/88` steps, `176` verified `INTERNAL_RL_POOL` examples (`70,943` supervised tokens), `lr = 2.5e-5`, `dropout = 0.0`, `enable_per_fold_delta = false`, training loss `0.5817 → 0.1693`, `0` NaN skips, live serving parity **`PASS`**.
- **Stage 2 — Online Strict-Binary `Dr. GRPO`:** `64/64` steps off post-RFT (`256` online rollouts, `17` optimizer steps, `active_group_rate = 53.13%`, `159/256 = 62.11%` clean train passes, `run_python = 238/256 = 93.0%`), Deficit Round-Robin (`DRR`) stratification ON, `kl_coef = 0.0`, `dropout = 0.0`, `last_kl_k3 = 0.004729 < 0.05`, live serving parity **`PASS`**, `0` NaNs, `0` OOMs, `0` spec-holes, `0` form faults, `0` `sorryAx`.

---

## 3. Main Results: Monotonic Climb Across All Four Realms (`176` Paired Unseen Rollouts)

All three arms were evaluated on the exact same `44` unseen scrubbed `INTERNAL_RL_POOL` tasks × `k = 4` = `176` rollouts (`seed = 20262847`, `parity = PASS`):

| Stage / Arm (`176` Paired Rollouts) | Overall (`176`) | 95% Wilson CI | Active Groups (`44`) | All-Fail Groups (`44`) | `run_python` Rate | Exact McNemar vs. Zero-Shot |
|---|---:|---|---:|---:|---:|---|
| **Step 3b-0: Scrubbed Zero-Shot Trunk** | `72 / 176` (`40.91%`) | `[33.91%, 48.29%]` | `15 / 44` (`34.09%`) | `19 / 44` (`43.18%`) | `0.00%` | Baseline |
| **Step 3b-1: Clean-Room Python RFT (`88` steps)** | `92 / 176` (`52.27%`) | `[44.92%, 59.52%]` | `21 / 44` (`47.73%`) | — | **`93.18%`** (`164/176`) | **`+11.36 pp`** (`+39 / -19`, **`p = 0.011928`**) |
| **Step 3b-2: Online `Dr. GRPO` (`64` steps)** | **`97 / 176` (`55.11%`)** | `[47.73%, 62.27%]` | **`24 / 44` (`54.55%`)** | **`8 / 44` (`18.18%`)** | `89.20%` | **`+14.20 pp`** (`+43 / -18`, **`p = 0.001868`**) |

### 3.1 Realm-by-Realm Breakdown (`44` Rollouts per Realm)

| Physical / Biological Realm (`11` Families × `k = 4`) | Zero-Shot (`0.0%` Python) | Post-RFT (`93.2%` Python) | Post-`Dr. GRPO` (`89.2%` Python) | Net Lift vs. Zero-Shot | All-Fail Families (Post-GRPO) |
|---|---:|---:|---:|---:|---:|
| **Realm 1 — `Micro` (Quantum / Bell / QCA)** | `4 / 44` (`9.09%`) | **`15 / 44` (`34.09%`)** | **`15 / 44` (`34.09%`)** | **`+25.00 pp` (`3.75×`)** | Reduced (`10/11` all-fail broken; `6/11` active post-RFT) |
| **Realm 2 — `Meso` (Condensed Matter / Lattices)** | `25 / 44` (`56.82%`) | `28 / 44` (`63.64%`) | **`30 / 44` (`68.18%`)** | **`+11.36 pp`** | **`0 / 11`** (zero all-fail families) |
| **Realm 3 — `Macro` (GR / Astrophysics)** | `22 / 44` (`50.00%`) | **`27 / 44` (`61.36%`)** | **`27 / 44` (`61.36%`)** | **`+11.36 pp`** | Reduced cleanly |
| **Realm 4 — `Bio / Mind` (Genetics / Neural)** | `21 / 44` (`47.73%`) | `22 / 44` (`50.00%`) | **`25 / 44` (`56.82%`)** | **`+9.09 pp`** | **`0 / 11`** (zero all-fail families) |

Online `Dr. GRPO` added `+5/176` (`+2.84 pp`, `22` gained vs. `17` lost, `p = 0.5224`) on top of post-RFT—specifically sharpening `bio` (`22 → 25/44`) and `meso` (`28 → 30/44`) to **`0/11` all-fail families each** while consolidating `macro` (`27/44`) and `micro` (`15/44`).

---

## 4. `probes_v2` Readiness, Mode-Connected Weight Geometry & `100%` Blind Routing

| Checkpoint / Composition | `probes_v2` (`19`, `T = 0`) | Probe 1: Zero-Sys (`6`) | Probe 2: Direct (`6`) | Probe 2: Phantom Calls (`6`) | Probe 3: Prove/Disprove (`7`) |
|---|---:|---:|---:|---:|---:|
| Untouched Trunk (`merged_r12_r18_linear`) | `3 / 19` (`15.79%`) | `1 / 6` (`16.7%`) | `0 / 6` (`0.0%`) | `3 / 6` (`50.0%`) | `2 / 7` (`28.6%`) |
| **`Step 3b-2 Dr. GRPO` Specialist** | **`5 / 19` (`26.32%`)** | **`2 / 6` (`33.3%`)** | **`1 / 6` (`16.7%`)** | `1 / 6` (`16.7%`) | `2 / 7` (`28.6%`; `50%` counterexample) |
| **`soup_grpo_alpha_50` (Rank-16 QR-SVD Soup)** | **`5 / 19` (`26.32%`)** | **`2 / 6` (`33.3%`)** | **`1 / 6` (`16.7%`)** | **`0 / 6` (`0.0%`)** | `2 / 7` (`28.6%`; `50%` counterexample) |

- **Mode-Connected Low-KL Basin (`96/96` LoRA Modules):** Clean-room Python RFT and online `Dr. GRPO` stayed tightly mode-connected to the reigning trunk without drifting into a disconnected basin: `trunk_vs_rft` `global_dw_cosine = 0.995487` (`9.49%` relative Frobenius shift), `trunk_vs_grpo` `global_dw_cosine = 0.995392` (`9.59%` shift), and `rft_vs_grpo` `global_dw_cosine = 0.999931` (`1.17%` shift). Rank-16 thin QR-SVD soups across `alpha ∈ {0.25, 0.50, 0.75}` retained **`99.9991%–99.9996%`** of total spectral energy.
- **Zero-Forgetting Deployment (`68 / 68 = 100.0%` Blind Routing):** `LowKLLoRARouter` (`dynamic_top_1`) routed `24/24` trunk holdout tasks and `44/44` scrubbed Quartet tasks using raw prompt text alone (`0` domain hints, `0` misses), guaranteeing exact **`61/96` (`63.54%`) / `0.00 pp` trunk forgetting** while promoting `step3b_grpo_adapter.tar.gz` as Julie's active `scientific_discovery` specialist.

---

## 5. Forensic Audit, Cryptographic Custody & Economics

- **100% Raw-Trace Audit & Custody:** Every Step 3b train, holdout, and probe trace was forensically audited with **`0`** `sorryAx` passes, **`0`** custom axiom violations, **`0`** spec-holes, **`0`** form faults, **`0`** NaNs, and **`0`** infra errors. All **`5 / 5`** SHA-256 run artifacts verified bit-identical (`merkle_root: 55f942f9c7b0b45e4933c8318cc077733510519b8152d842a618d37c66cc055e`) and hash-chained in our internal Self-Improvement Memory ledger (`SIM-0030`).
- **Clean-Room Economics:** `100%` clean-room procedural synthesis (**zero external LLM API calls, zero closed-model teacher distillation**) paired with compiled deterministic zero-dependency Rust verifiers (**`$0.00` per-rollout judge API cost**).

*Be the tide. Raise all intelligence.*
