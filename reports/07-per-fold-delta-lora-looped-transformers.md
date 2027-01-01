# Per-Fold Delta LoRA for Native Looped Transformers: Training-Time Interference Scaffolding and Zero-Overhead Inference Removal

**Technical Report EFM-TR-07** · **English for Machines (Julie Sovereign RLVR Lineage)**  
**Date:** December 23, 2026  
**Author:** Michael Spletstoser (`ICodeService4u`, ORCID: `0009-0007-4568-3318`), English for Machines  
**Zenodo DOI:** [`10.5281/zenodo.25840747`](https://doi.org/10.5281/zenodo.25840747) *(v1.1; Concept DOI: `10.5281/zenodo.25817830`)*  
**Companion Reports:** [EFM-TR-01: Zero Gradient](./01-zero-gradient-at-the-frontier.md) · [EFM-TR-02: 4K Schematics](./02-no-planted-traps-4k-schematics.md) · [EFM-TR-03: Domains Are Dead](./03-domains-are-dead-generalist-reasoning-stack.md) · [EFM-TR-04: Project Laura](./04-project-laura-vision-tower-lora-disentanglement.md) *(led by Brian Kam)* · [EFM-TR-05: Single-GPU Formal Proof RLVR](./05-single-gpu-formal-proof-rlvr.md) · [EFM-TR-06: Procedural Grading (PDF)](./06-procedural-grading-study.pdf) *(co-authored with Brian Kam)*  
**Artifacts & Reproducibility:** [Storefront & Open Benchmarks](https://github.com/ICodeService4u/english-for-machines) · [PDF Version](./07-per-fold-delta-lora-looped-transformers.pdf)

---

## Abstract

Native looped transformers increase effective compute depth per token without scaling total parameter count by executing a shared middle block of transformer layers recursively across multiple passes ("folds") per forward pass. While parameter-efficient at pretraining, this weight-sharing topology breaks standard Low-Rank Adaptation (LoRA) during online reinforcement learning with verifiable rewards (RLVR): attaching a single shared adapter forces early-pass parsing, mid-pass reasoning, and final-pass output refinement to write conflicting updates into the exact same low-rank subspace.

In **EFM-TR-07**, we evaluate **Shared + Zero-Init Per-Fold Delta LoRA** on **`thinkingmachines/Inkling-2-Mini-Base`** (a 128-expert top-8 MoE native 3-loop transformer) inside our sovereign single-GPU RLVR loop (**Julie**), using **100% clean-room procedural synthesis** (zero external LLM API calls, zero closed-model teacher distillation) and compiled **Rust and Lean 4 verifiers** (**`0` LLM judges**, **`$0.00` per-rollout judge API cost**). Across an exact **`0`-parameter-difference Gate 4 head-to-head trial**, a **`5 × 96 = 480`-rollout paired-seed causal inference ablation**, and an independent **`192`-rollout replication at `6.4×` larger delta norm**, we report four concrete findings:

1. **Expanding looped-layer shared-only LoRA rank `2.5×` produces literally `+0.00 pp` (pure dead capacity):** Expanding shared LoRA rank `2.5×` on all `48` looped projections (`r = 16 → 40`, while keeping the `48` non-looped projections at `r = 16` — a `1.75×` total trainable-parameter expansion from **`6,684,672`** [`6.68M`] to **`11,698,176`** [`11.70M`], **Arm A Control**) yields **`46 / 96` (`47.92%`)** on `24` completely unseen held-out tasks (`k = 4`), matching our `r = 16` baseline (`46 / 96`) identically.
2. **Reallocating the exact same `11,698,176` parameters into per-fold deltas breaks `50%` and cuts early KL drift `10.1×`:** Splitting the identical parameter budget into a shared `r_s = 16` trunk plus three zero-initialized `r_f = 8` pass-specific deltas (**Arm B Treatment**) across all `48` looped attention projections (`layers 6..17` × `q, k, v, o`) reaches **`49 / 96` (`51.04%`, `+3.12 pp`)** at identical `opt_step = 5` with **zero domain regressions**, cuts Step 12 diagnostic KL **`10.1×`** (`0.011858 → 0.001170`), and maintains pairwise cosine magnitude `|cos| ≤ 0.0051` across all `48/48` looped projections (proving non-collapse under shared RLVR gradients).
3. **Self-falsification surprise — Per-Fold Deltas act as removable "training wheels" (`54.17%` at zero extra serving cost):** Running a `5 × 96 = 480`-rollout paired-seed causal inference ablation on the frozen `Arm B step_0048` checkpoint (zero retraining) confirms that permuting `[2, 1, 0]` or functionally averaging `mean(ΔW_t)` flips more top-1 tokens (`15.62%` / `14.06%` vs `10.94%`), degrades the `formal + cyber` subtotal under every permutation/average (`12/56 → 8/56` reversed, `10/56` cyclic/averaged), and collapses `cyber_antijam_slot_schedule` (`2/8 → 0/8`). Yet latching the per-fold deltas **completely OFF at inference (`Zero-Delta`, reverting to the stock `r = 16` shared trunk)** *raises* overall strict pass rate from **`45 / 96` (`46.88%`) to `52 / 96` (`54.17%`, `+7.29 pp`, exact McNemar `p = 0.0391`)** by recovering low-weight enterprise audit rooms (`33/40 → 39/40`) while matching hard formal + cyber tasks (`13/56`).
4. **Directional `2/2` replication at `6.4×` larger delta norm (`Julie-r13`) reveals a high-norm specialization boundary:** On a second, independently trained checkpoint (`Julie-r13 step_0048`, `fold_b_mean_l2 = 0.017278` vs `0.002691`), unbolting the deltas again nudges overall strict pass upward (`46/96 = 47.92%` ON → **`49/96 = 51.04%` OFF**, `+3.12 pp`, non-significant on its own at McNemar `p = 0.6072`; pooled across both checkpoints `n = 192` per arm: `91/192 = 47.40%` ON vs `101/192 = 52.60%` OFF, `+5.21 pp`, exact pooled McNemar `p = 0.0639` on `7` normal-only vs `17` zero-only pairs), while revealing that at `6.4×` heavier norm the deltas begin storing narrow domain skill (`cyber_iam_delegation_safety` `8/8` ON vs `5/8` OFF).

Taken together, our results show that **Per-Fold Delta LoRA works primarily as a training-time gradient-interference scaffold**: bolting on pass-specific deltas during RLVR absorbs `3×` cross-fold conflict so the compact shared trunk learns cleanly, and unbolting them afterward delivers higher holdout accuracy on a **stock `r = 16` LoRA with zero extra serving latency, zero custom runtime kernels, and zero inference overhead**.

---

## 1. Architectural Motivation: Why Looped Transformers Break Standard LoRA

Native looped transformers such as **`thinkingmachines/Inkling-2-Mini-Base`** achieve deeper recurrent reasoning per token by applying a shared middle block of transformer layers multiple times before unembedding. In `Inkling-2-Mini-Base`:

- The text tower contains **`96`** target attention projections (`q, k, v, o` across all `24` layers).
- The middle block (**layers `6` through `17`**, `12` layers × `4` projections = **`48` looped attention projections**) executes **`T = 3` recursive passes (`Fold 0`, `Fold 1`, `Fold 2`)** per forward pass over the **same base weights**. The remaining `48` non-looped projections (`layers 0..5` and `18..23`) execute once per token.

When a standard LoRA adapter `ΔW = (α / r) · B A` is attached to a looped projection, the exact same low-rank update is injected at three distinct computational stages on every token:

1. **Fold 0 (early pass):** parsing raw workspace context, tool schemas, and problem constraints.
2. **Fold 1 (middle pass):** composing multi-step intermediate state, algebraic structure, or protocol invariants.
3. **Fold 2 (final pass):** refining and emitting the exact verified tool call or formal proof syntax.

Under online policy-gradient RLVR (Dr. GRPO), scalar task rewards backpropagate through all three loop iterations into the same `(A, B)` matrices. Even when looped-layer rank `r` is scaled aggressively, forcing one static matrix to serve three incompatible pass-level roles causes **cross-fold gradient collision** and **compounded KL policy drift**.

---

## 2. Method & Exact `0`-Parameter-Difference Experimental Protocol

### 2.1 Shared + Zero-Init Per-Fold Delta LoRA

For each of the `48` looped attention projections in layers `6..17`, we decompose the effective low-rank adaptation at loop pass `t ∈ {0, 1, 2}` into a **shared trunk** plus a **pass-specific delta**:

> `ΔW_eff(t) = (α_s / r_s) · B_s A_s + (α_f / r_f) · B_t A_t`, for `t ∈ {0, 1, 2}`

- **Shared trunk `(A_s, B_s)`:** standard LoRA of rank `r_s = 16`, active on all passes across all `96` attention projections (`6,684,672` parameters: `3,342,336` in non-looped layers + `3,342,336` in looped layers).
- **Per-fold deltas `(A_t, B_t)`:** three independent low-rank pairs of rank `r_f = 8` (`alpha_f = 16`, `5,013,504` additional parameters) attached strictly to the `48` looped projections. Each `A_t` uses Kaiming-uniform initialization and each `B_t` is initialized to **exact zero (`0.0`)**, guaranteeing that Step 0 forward passes are bit-identical to the shared-only model.
- **Inference-time unbolting (`Zero-Delta`):** Setting a single boolean latch disables all `(A_t, B_t)` contributions at inference, reducing the deployed model strictly to the stock `r = 16` shared trunk (`6,684,672` parameters) with **zero extra FLOPs, zero extra adapter memory, and zero custom serving code**.

### 2.2 Exact Parameter-Matched Gate 4 A/B Design (`SIM-0011`)

To rule out raw parameter-count advantages, we matched trainable parameter counts to the **exact integer** across both arms on a single `96 GB` GPU (`bfloat16`, `dropout = 0.0`, `kl_coef = 0.0` MoE Dr. GRPO, `use_cache = False` for exact `log_old` recomputation, pre-backward finiteness guard, and a locked PyTorch serving-parity gate verifying `96/96` LoRA modules active with `0.00` base/adapter toggle error). In **Arm A Control**, `rank_pattern` expanded all `48` looped projections `2.5×` from `r = 16` (`3,342,336` params) to `r = 40` (`8,355,840` params) while keeping the `48` non-looped projections at `r = 16` (`3,342,336` params), totaling **`11,698,176`** trainable parameters (`1.75×` total vs. `Julie-r10`):

| Configuration | Adapter Structure | Trainable Params | Param Delta vs Control | Evaluated Step |
|---|---|---:|---:|---:|
| **Baseline (`Julie-r10`)** | Shared-only `r = 16` (all `96` projections) | `6,684,672` (`6.68M`) | — | Baseline |
| **Arm A Control (`TR07-ArmA`)** | Shared `r = 40` on `48` looped (`2.5×` rank) + `r = 16` on `48` non-looped | **`11,698,176`** (`1.75×` total) | `0` (reference) | `opt_step = 5` (Step `36 + 12` resume = `48` total) |
| **Arm B Treatment (`TR07-ArmB`)** | Shared `r_s = 16` (all `96`) + `3 × r_f = 8` Per-Fold Deltas (`48` looped) | **`11,698,176`** (`1.75×` total) | **`0` (exact parity)** | `opt_step = 5` (Step `48`) |

### 2.3 Zero-Leak, Zero-Judge Unseen Holdout Suite

All evaluations run on **`24` completely unseen held-out tasks** generated from cryptographically disjoint holdout seeds (`600` and `601`, zero overlap with training pools) with `k = 4` rollouts per task (**`96` rollouts per condition**), **zero hints**, **zero LLM judges (`$0.00` per-rollout judge API cost)**, and strict binary verification (`1.0` iff all deterministic Rust/Lean 4 invariants hold with `0` `sorryAx` and `0` statement tampering, else `0.0`):

- **`records` (`10` tasks × `4` = `40` rollouts):** Multi-file enterprise & science audit rooms (assay lab, biocompute lab, business ops, chemistry lab, finance firm, healthcare clinic, legal firm, SaaS firm, security firm, sky lab) verified by compiled Rust `factory_core`.
- **`cyber_proto` (`8` tasks × `4` = `32` rollouts):** Defensive formal protocol proofs (anti-jamming slot schedules Tier 4, BFT quorum slashing Tier 3, IAM delegation safety Tier 3, rate-limiter DoS Tier 2) verified by compiled Rust `cyber_proto` / `efmc` → Lean 4.
- **`formal_math` (`6` tasks × `4` = `24` rollouts):** Formal mathematical proofs (Tier 1 induction/SoS, Tier 2–3 cone positivity, Tier 4 extremal constructive witnesses) verified by compiled Rust `efmc` → Lean 4.

---

## 3. Gate 4 Head-to-Head Results: Dead Capacity vs. Breaking `50%`

| Metric | `Julie-r10` (`r=16` Shared) | `Arm A Control` (`r=40` Looped Shared) | `Arm B Treatment` (`r_s=16 + 3×r_f=8`) | Arm B vs Arm A Δ |
|---|---:|---:|---:|---:|
| **Trainable Parameters** | `6,684,672` (`6.68M`) | **`11,698,176`** | **`11,698,176`** | **`0` params** |
| **Optimizer Updates / Steps** | — | `opt_step = 5` (`36 + 12` steps) | `opt_step = 5` (`48` steps) | Identical `opt_step` |
| **Overall Strict Pass (`96` rollouts)** | `46 / 96` (`47.92%`) | `46 / 96` (`47.92%`) | **`49 / 96` (`51.04%`)** | **`+3.12 pp` (`+3`)** |
| **`records` (`40` rollouts)** | `37 / 40` (`92.50%`) | `37 / 40` (`92.50%`) | **`39 / 40` (`97.50%`)** | **`+5.00 pp`** |
| **`cyber_proto` (`32` rollouts)** | `8 / 32` (`25.00%`) | `8 / 32` (`25.00%`) | **`9 / 32` (`28.12%`)** | **`+3.12 pp`** |
| **`formal_math` (`24` rollouts)** | `1 / 24` (`4.17%`) | `1 / 24` (`4.17%`) | `1 / 24` (`4.17%`) | `0.00 pp` (tie) |
| **Early Diagnostic KL (`kl_k3`, Step 12)** | — | `0.011858` *(Step 24: `0.011298`)* | **`0.001170`** *(Step 24: `0.001986`)* | **`10.1×` lower** |
| **Final Diagnostic KL (`kl_k3`)** | `0.0160` | `0.001999` *(Step 36; `0.0000` on `+12` no-opt resume)* | **`0.002773`** *(Step 48)* | `+0.000774` vs. Arm A Step 36 (`18×` below `0.05` cap) |
| **Parity / Stability (`1× 96 GB` GPU)** | `PASS`, `0` NaNs | `PASS`, `0` NaNs | **`PASS`, `0` NaNs, `0` OOMs** | Clean |

### Key Empirical Observations
1. **Looped-layer `r = 40` shared LoRA was `100%` dead capacity:** Expanding looped-layer shared rank `2.5×` (`1.75×` total trainable parameters: `6.68M → 11.70M`) yielded literally **`+0.00 pp`** across every domain (`46/96` overall, `37/40` records, `8/32` cyber, `1/24` math). The bottleneck on native looped transformers is **pass-level interference**, not raw low-rank capacity.
2. **First `>50%` unseen holdout with zero regressions:** Under Arm B, `records_healthcare_clinic` (Tier 3) rose `2/4 → 4/4`, `records_chemistry_lab` rose `3/4 → 4/4` (`9/10` enterprise rooms swept `4/4`), and `cyber_antijam_slot_schedule` (Tier 4) doubled `1/8 → 2/8` while `cyber_iam_delegation_safety` held `7/8`.
3. **`10.1×` early policy-drift stabilization:** Early `kl_k3` dropped from `0.011858` (Arm A, Step 12; `0.011298` at Step 24) to `0.001170` (Arm B, Step 12; `0.001986` at Step 24), and remained at `0.002773` through Step 48.

---

## 4. Weight-Space Geometry: What `|cos| ≤ 0.0051` Proves (and Does Not Prove)

Inspecting the trained `Arm B step_0048` checkpoint across all **`48` looped attention projections** shows:

- **Even active learning across all three loop passes:** Mean L2 norm of the zero-initialized `B_t` matrices grew symmetrically across folds:
  - Fold 0 mean L2: **`0.002651`**
  - Fold 1 mean L2: **`0.002653`**
  - Fold 2 mean L2: **`0.002768`**
  - Overall mean L2: **`0.002691`**
- **Pairwise cosine similarity across all `48/48` projections stayed within `|cos| ≤ 0.0051`.**

> **Methodological Honesty Note:** In high-dimensional parameter spaces, three independently initialized random low-rank `A_t` matrices span nearly orthogonal subspaces at initialization. Therefore, `|cos| ≤ 0.0051` does **not** demonstrate that three initially parallel updates rotated 90 degrees apart. What it **does** establish is **non-collapse under shared RLVR gradients**: if Fold 0, Fold 1, and Fold 2 actually wanted the same functional update, repeated GRPO updates from shared scalar rewards would pull their effective `ΔW_t = B_t A_t` matrices toward positive alignment (`cos → +1`). Across all `48/48` projections, no collapse occurred.

---

## 5. 480-Rollout Causal Inference Ablation: The "Training Wheels" Discovery (`SIM-0012`)

Weight-space orthogonality and A-vs-B curves cannot by themselves distinguish whether per-fold deltas are **causally required at inference** or act primarily as a **training-time regularizer**. To falsify our own hypothesis directly, we froze `Arm B step_0048` (`fold_b_mean_l2 = 0.002691`, zero retraining) and ran **`5 × 96 = 480` paired-seed rollouts** across five exact inference-time interventions:

1. **Normal `[0, 1, 2]`:** learned fold order.
2. **Reversed `[2, 1, 0]`:** swaps Fold 0 and Fold 2 deltas.
3. **Cyclic `[1, 2, 0]`:** shifts every fold delta by one pass.
4. **Fold-Averaged `mean(ΔW_t)`:** replaces each pass's delta with the exact functional average `(1/3) · Σ_{t=0..2} ΔW_t(x)` on all passes.
5. **Zero-Delta (Unbolted):** PyTorch-verified latch disabling all per-fold deltas so only the stock `r = 16` shared trunk runs.

> **Protocol Note (Section 3 `49/96` vs. Section 5.2 `45/96` Baseline):** Section 3 evaluated `Arm B step_0048` under the initial Gate 4 A/B harness (global RNG seed `20261236` across sequential tasks, shorter per-turn decode cap, pre-hardening verifier builds, scoring `49/96`: `records 39/40`, `formal_math 1/24`). The five-condition causal ablation below re-evaluated the **exact same frozen checkpoint** under a strict per-task paired seed schedule (`20261236 + task_idx * 1009`), expanded per-turn decode (`max_new_tokens = 1280`, `temperature = 0.8`, `top_p = 0.95`), and updated deterministic verifiers (lifting `formal_math` `1/24 → 3/24` while stochastic `records` sampling shifted `39/40 → 33/40`, giving `45/96 = 46.88%`). Every causal contrast in Table 5.2 is strictly paired against that identical `45/96` baseline.

### 5.1 Deterministic Forward-Pass Logit Perturbation (`64` Positions Across `4` Holdout Prompts)

| Inference Intervention vs. Normal `[0, 1, 2]` | `max \|Δlogit\|` | `mean \|Δlogit\|` | `mean KL` | `max KL` | Top-1 Token Flips (`64` pos) |
|---|---:|---:|---:|---:|---:|
| **Reversed `[2, 1, 0]`** | `3.784` | `0.430` | `0.0274` | `0.2609` | **`15.62%` (`10/64`)** |
| **Cyclic `[1, 2, 0]`** | `4.690` | `0.443` | `0.0214` | `0.2773` | `10.94%` (`7/64`) |
| **Fold-Averaged `mean(ΔW_t)`** | **`5.745`** | **`0.504`** | **`0.0347`** | **`0.4817`** | **`14.06%` (`9/64`)** |
| **Zero-Delta (Shared `r=16` Trunk Only)** | `4.659` | `0.409` | `0.0224` | `0.1739` | `10.94%` (`7/64`) |

### 5.2 End-to-End 24-Task Held-Out Strict Pass Rates (`96` Rollouts/Condition, Paired Seeds)

| Inference Condition | Overall (`96`) | 95% Wilson CI | `formal + cyber` (`56`) | `cyber_proto` (`32`) | `formal_math` (`24`) | `records` (`40`) | Exact McNemar `p` vs Normal |
|---|---:|---|---:|---:|---:|---:|---:|
| **Normal `[0, 1, 2]`** | `45 / 96` (`46.88%`) | `[37.21%, 56.78%]` | `12 / 56` (`21.43%`) | `9 / 32` (`28.12%`) | `3 / 24` (`12.50%`) | `33 / 40` (`82.50%`) | — |
| **Reversed `[2, 1, 0]`** | `48 / 96` (`50.00%`) | `[40.19%, 59.81%]` | `8 / 56` (`14.29%`) | `6 / 32` (`18.75%`) | `2 / 24` (`8.33%`) | `40 / 40` (`100.00%`) | `0.5488` |
| **Cyclic `[1, 2, 0]`** | `47 / 96` (`48.96%`) | `[39.19%, 58.80%]` | `10 / 56` (`17.86%`) | `8 / 32` (`25.00%`) | `2 / 24` (`8.33%`) | `37 / 40` (`92.50%`) | `0.7744` |
| **Fold-Averaged `mean(ΔW_t)`** | `46 / 96` (`47.92%`) | `[38.20%, 57.80%]` | `10 / 56` (`17.86%`) | `8 / 32` (`25.00%`) | `2 / 24` (`8.33%`) | `36 / 40` (`90.00%`) | `1.0000` |
| **Zero-Delta (Wheels OFF)** | **`52 / 96` (`54.17%`)** | `[44.23%, 63.78%]` | **`13 / 56` (`23.21%`)** | **`9 / 32` (`28.12%`)** | **`4 / 24` (`16.67%`)** | **`39 / 40` (`97.50%`)** | **`0.0391`** (`+7`: `8` vs `1`) |

### 5.3 Interpreting the Split: Why Unbolting the Deltas Beats Keeping Them On

This paired ablation uncovers two simultaneous effects that pure A-vs-B curves completely miss:

1. **Pass-specific specialization IS mechanistically real:** Mis-ordering (`Reversed`, `Cyclic`) or smearing (`Fold-Averaged`) the three fold deltas perturbs logits and flips top-1 tokens **more severely** than removing them (`15.62%` / `14.06%` vs `10.94%`), degrades the **`formal + cyber` subtotal** under every permutation/average (`12/56 → 8/56` reversed, `10/56` cyclic/averaged), collapses `cyber_antijam_slot_schedule` from `2/8` to **`0/8`** under all three mis-orderings, and reduces `math_shannon_t1_induction_sos` from `3/8` to `2/8` *(while `cyber_iam_delegation_safety` moved `7/8` Normal → `6/8` Reversed and `8/8` Cyclic/Averaged/Zero-Delta)*.
2. **Yet unbolting the deltas completely (`Zero-Delta`) yields the highest overall score (`54.17%`, `p = 0.0391`):** Removing the per-fold deltas rescues `records` (`33/40 → 39/40`, `+15.0 pp`, a `10%`-weight anti-forgetting anchor domain during GRPO) while matching/edging `formal + cyber` (`13/56` vs `12/56`). Notably, *all* four fold perturbations lifted `records` above `Normal`'s `33/40` draw (including `Reversed [2, 1, 0]` at `40/40`), and `p = 0.0391` is an unadjusted rollout-level contrast across the four interventions in Table 5.2 (Bonferroni-adjusted `p = 0.1564`), which is why the independent `Julie-r13` replication below and the `Julie-r18` replication in `EFM-TR-09` are load-bearing.

The cleanest physical mental model is **training wheels on a bicycle**:
- Training with **no wheels** (shared-only `r = 40` on looped layers) forces all three loop passes to fight inside one low-rank subspace (`10.1×` higher early KL, `+0.00 pp` dead capacity).
- Bolting on **three pass-specific training wheels** during RLVR absorbs the cross-fold gradient clash so the compact `r = 16` shared trunk learns a cleaner `54.17%` policy.
- **Unbolting the training wheels at inference (`Zero-Delta`)** removes cross-domain drag on low-weight domains and reverts to a stock `r = 16` adapter (`6.68M` params) with **zero extra inference latency or serving complexity**.

---

## 6. Independent Replication at `6.4×` Larger Delta Norm (`Julie-r13`, `SIM-0014`)

To test whether the training-wheel effect persists as per-fold deltas grow much larger over additional RLVR rounds, we tracked our downstream lineage across **`Julie-r12-v2 step_0048`** (`fold_b_mean_l2 = 0.005023`, `Normal [0,1,2] = 51/96 = 53.12%`, CI `[43.22%, 62.79%]`: `records 39/40`, `cyber_proto 9/32` with `cyber_iam 8/8`, `formal_math 3/24`) and ran an independent paired-seed `Normal [0, 1, 2]` vs. `Zero-Delta` replication (`seed = 20261236`, `2 × 96 = 192` rollouts) on **`Julie-r13 step_0048`**, where `fold_b_mean_l2` had grown **`6.4×` larger** (`0.017278` vs `0.002691` on `Arm B`).

*(Note: prior to `Julie-r13`, we also ran a clean-room `run_python`-first SFT refresh on internal pools to cure `0%` tool exploration on unseen hard formal/cyber families.)*

### 6.1 `Julie-r13 step_0048` Paired Replication (`fold_b_mean_l2 = 0.017278`, `192` Rollouts)

- **64-position deterministic logit check (`Zero-Delta` vs `Normal`):** `max |Δlogit| = 5.3356`, `mean |Δlogit| = 0.4533`, `mean KL = 0.011579`, `max KL = 0.097862`, `top1_flips = 2/64` (`3.12%`).

| Domain Slice | `Normal [0, 1, 2]` (Pass / `run_python`) | `Zero-Delta` (Pass / `run_python`) | Paired McNemar (`both` / `norm` / `zero`, `p`) |
|---|---|---|---|
| **Overall (`96`)** | `46 / 96` (`47.92%`, CI `[38.20%, 57.80%]`) · `py 59/96` (`61.46%`) | **`49 / 96` (`51.04%`, CI `[41.20%, 60.81%]`)** · `py 57/96` (`59.38%`) | `40` / `6` / `9` (**`+3`**, `p = 0.6072`) |
| **`records` (`40`)** | `35 / 40` (`87.50%`) · `py 40/40` (`100.0%`) | **`37 / 40` (`92.50%`)** · `py 40/40` (`100.0%`) | `33` / `2` / `4` (`+2`, `p = 0.6875`) |
| **`cyber_proto` (`32`)** | **`9 / 32` (`28.12%`)** · `py 8/32` (`25.00%`) | `8 / 32` (`25.00%`) · `py 9/32` (`28.12%`) | `5` / `4` / `3` (`-1`, `p = 1.0000`) |
| **`formal_math` (`24`)** | `2 / 24` (`8.33%`) · `py 11/24` (`45.83%`) | **`4 / 24` (`16.67%`)** · `py 8/24` (`33.33%`) | `2` / `0` / `2` (`+2`, `p = 0.5000`) |
| **`math + cyber` (`56`)** | `11 / 56` (`19.64%`) · `py 19/56` (`33.93%`) | **`12 / 56` (`21.43%`)** · `py 17/56` (`30.36%`) | `7` / `4` / `5` (`+1`, `p = 1.0000`) |

### 6.2 What `Julie-r13` Adds: High-Norm Tradeoff & Zero-Shot `run_python` Transfer

1. **Direction held `2/2`, with a real high-norm caveat:** Unbolting the deltas again moved overall pass rate higher (`47.92% → 51.04%`, `+3.12 pp`; non-significant on `r13` alone at `p = 0.6072`, while pooled across both independent checkpoints `n = 192` per arm gives `91/192 = 47.40%` ON vs `101/192 = 52.60%` OFF, `+5.21 pp`, exact pooled McNemar `p = 0.0639` on `7` normal-only vs `17` zero-only pairs). Again, `records` recovered (`35/40 → 37/40`), `formal_math` doubled (`2/24 → 4/24`, `math_shannon_t1_induction_sos` reaching `4/8`), and `cyber_antijam_slot_schedule` hit a new unseen holdout record (`1/8 → 3/8 = 37.50%`). However, at `6.4×` larger delta norm, `Normal [0,1,2]` held `cyber_iam_delegation_safety` at **`8/8` (`100%`)** versus **`5/8` (`62.5%`)** under `Zero-Delta`. In practical terms: riding too long on heavy training wheels allows narrow domain skills to migrate into the deltas instead of consolidating solely into the shared trunk—motivating **periodic delta decay/unbolting between rounds** and **orthogonal gradient projection (DiGPro)**, which is under active testing in `Julie-r14`.
2. **Zero-shot `run_python` transfer confirmed:** Unseen `math + cyber` Python execution jumped from **`0%` (`Julie-r12-v2`) → `33.93%` (`19/56` `Normal`) / `30.36%` (`17/56` `Zero-Delta`)**, reaching `6/8` (`75.0%`) on `math_shannon_t4_extremal` and `5/8` (`62.5%`) on `cyber_antijam_slot_schedule` under `Zero-Delta` (`5/8` and `4/8` under `Normal`), unlocking the `3/8` unseen anti-jam pass high.

---

## 7. Engineering Discipline, Honest Reverts & Limitations

### 7.1 Self-Improvement Memory & Honest Negative Controls
`EFM-TR-07` was developed inside a SHA-256 hash-chained **Self-Improvement Memory (`SIM`)** logging failed and reverted interventions alongside promotions:

- **Privileged self-teacher revert (`SIM-0007` → `SIM-0008`):** Before adopting Per-Fold Delta LoRA, we tested exposing reference witnesses inside a self-teacher prompt to crack `0%`-pass frontier tasks. Forensic trace inspection revealed that all **`7 / 7`** harvested passes were verbatim oracle copy-paste teleportation without reading workspace inputs. We **reverted, quarantined all `7/7` traces (never trained on)**, added an AST derivation gate and surprisal guard, and re-ran cleanly with strategy-only hints (`SIM-0008`), which honestly yielded **`0 / 96`** passes.
- **Zero-dead-gradient scheduling (`SIM-0010`):** Shifting from uniform 6-domain sampling (`54.3%` dead GRPO groups) to `90%` active frontier domains + `10%` records anchor lifted unseen holdout accuracy `+5.21 pp` (`42.71% → 47.92%`) prior to `EFM-TR-07`.
- **Form-fault elimination under the Fair-Grading Law:** Forensic trace audits caught and eliminated verifier form faults (backward `when n >= 1` induction, chained `when a >= b >= c` comparisons, multi-argument `by witness(w1, w2, ...)` tactics) and truncated `<tool_call>` contrast poisoning before `r13` training.

### 7.2 Scope & Limitations
- **Sample size, clustering & confidence intervals:** Each holdout condition evaluates `24` unseen tasks × `k = 4` = `96` rollouts (95% Wilson CI half-width `~±9.8 pp`). Reported McNemar `p`-values are rollout-level paired tests across `24` tasks × `k = 4` seeds (and the `n = 192` pooled check re-evaluates the same `24` tasks across two checkpoints), so they treat rollouts as conditionally independent given task prompts rather than task-clustered. While the `Arm B` `Zero-Delta` lift is statistically significant at the rollout level (`McNemar p = 0.0391`), the `Julie-r13` replication (`+3.12 pp`, `p = 0.6072`) and two-checkpoint pooled lift (`+5.21 pp`, `p = 0.0639`) are directional rather than independently significant at `α = 0.05`.
- **Single looped architecture:** All runs were conducted on `thinkingmachines/Inkling-2-Mini-Base` (`T = 3` loops). Extending Per-Fold Delta scaffolding to other looped or recurrent depth-scaling models (`T = 2..8`) and comparing against periodic delta-annealing or orthogonal gradient projection remains open work.
- **Evaluation-only inference unbolting:** We tested binary unbolting (`scale = 0.0` vs `1.0`) at inference; continuous scaling (`scale ∈ [0, 1]`) and explicit consolidation schedules during training are natural next ablations.

---

## 8. Reproducibility, Disclosures & Locked Artifact Provenance

- **Open-Source Benchmarks (`822` verified tasks, `0` LLM judges, `$0.00` per-rollout judge API cost):** [GitHub Storefront](https://github.com/ICodeService4u/english-for-machines) · [Harbor Hub (`icodeservice4u`)](https://hub.harborframework.com/orgs/icodeservice4u) · [Prime Intellect Environments Hub](https://app.primeintellect.ai/dashboard/environments?ex_q=icodeservice4u) · [Kaggle Datasets & Benchmarks](https://www.kaggle.com/michaelspletstoser)
- **Zero-Judge & Clean-Room Provenance:** All task generation uses **zero external LLM API calls** and **zero closed-model teacher distillation**; all evaluation grades come strictly from compiled deterministic Rust (`factory_core`, `efmc`, `cyber_proto`) and Lean 4 verifiers (`0` `sorryAx`).
- **AI Assistance Disclosure:** AI-assisted tools were used for software engineering, literature search, data verification, plotting, and manuscript drafting and editing; the author assumes full responsibility for experimental design, execution integrity, statistical verification, and all claims in this report.

### Appendix: Locked Checkpoint Provenance (`adapter_model.safetensors` SHA-256)

Every reported evaluation maps to an immutable local trace ledger and SHA-256 adapter digest archived in our internal research manifest:

| Checkpoint | Step / `opt_step` | `fold_b_mean_l2` | SHA-256 Digest (`adapter_model.safetensors`) |
|---|---:|---:|---|
| `TR07-ArmA-Control` (`r=40` looped shared) | `36 + 12` / `opt=5` | `—` (shared-only) | `4d328be72739a5ad0330378b0d2da17e5a57575d1ccd7a5cb289b717a3c56a68` |
| `TR07-ArmB-FoldDelta` (`r_s=16 + 3×r_f=8`) | `48` / `opt=5` | `0.002691` | `797cf5ab68376c595f1ae8e0cc64af769df3ef81d1dc4e959d1fc5ee68e98e63` |
| `Julie-r12-v2` (post-audit clean round) | `48` / `opt=8` | `0.005023` | `ac3c122b463e82243efb6d3ee19d7debbf638a01879b60435ced4ddb363c5adc` |
| `Julie-r13` (pre-`r13` `run_python` SFT + GRPO) | `48` / `opt=11` | `0.017278` | `66a49e0f69eaa89530c84f8e11ee5d58645afeca871aff4ef02bd77edfe70dad` |

> **Be the tide. Raise all intelligence.**
