# Verification Architecture — English for Machines

> *telescopes for astronomy*  
> *microscopes for biology*  
> *code for computers*  
> *prose for machine minds*  
>
> — English for Machines

This document summarizes the engineering standards shared across English for Machines' RL environments and verified agent trace lines.

## 1. Zero LLM Judges — Deterministic Code Verification Only

Every task pass/fail decision (`0` or `1`) is decided entirely in deterministic code — with strict binary (`0.0`/`1.0`) evaluation and optional hard-guarded partial RLVR shaping where `passed == True` iff `reward == 1.0`:

- **Compiled Zero-Dependency Rust (`factory_core` — open-sourced under [`verifiers/factory_core/`](./verifiers/factory_core/)):** Enterprise and science records environments ship with a self-contained Rust grader (`cargo build --release --locked`, zero external crates) that verifies workspace SHA-256 digests, parses exact integer/fixed-point figures without IEEE-754 float drift, checks simulated app states, and runs identically across Linux, macOS, and Windows.
- **Cleanroom Proof Checker + Lean 4 Kernel:** Formal math environments pair a millisecond Rust front-end (`31 ms` vs `23.8 s` on a 6-proof suite; `24.8×` wall-clock / `~99×` per-core over 4-worker Lean 4 on 68 proofs) with full zero-sorry Lean 4 kernel verification and a SHA-256 cryptographic statement lock.
- **Adversarial Minimax Game Engines:** Text game environments (`Upstream`, `Park It`) run in compiled Rust with procedural seed generation (`100,500` seeds), exact minimax sample budgets, and pre-ship validation gates proving `66` scripted shortcut bots score `0.0%` while the exact reference solver scores `500/500`.
- **Multiplicative 4K Multimodal Grading:** Vision-language environments (`3840x2400` exhibits + archived governing docs) compute `reward = M_final * M_visual * M_search * M_interleaving` (with hard `0.0` anti-gaming guards on ungrounded guesses and hedging), enforcing crop containment, crop-area bounds, document retrieval, and multi-exhibit interleaving to block guessing, hedging, and decoy exploits.

## 2. Proven Both Ways & Rule P6 (Zero Format-Fail Poison)

Before any task ships:
1. **Reference Pass:** The canonical reference reply passes every check (`reward = 1.0`).
2. **Untouched Fail:** An untouched desk or no-tool run fails (`reward = 0.0`).
3. **Rule P6 (Wrong Value Only):** Every calibrated failure in an Exclusive Fail Pack is audited to be a genuinely wrong value or missing state transition — never a formatting mismatch or brittle parser glitch that would poison RLVR gradients.

## 3. Strict Separation Between RL Tasks and Agent Traces

- **Task Packs (Exclusive & Golden):** Ship **zero model traces**. They contain the frozen synthetic world, Docker MCP tool runtime, compiled deterministic grader, reference reply, and documentation.
- **Verified Agent Trace Packs:** Sold as separate non-exclusive SKUs generated exclusively on **permissively licensed open-weight models (MIT DeepSeek)** inside invented zero-PII worlds. Each pack includes code-verified passing SFT trajectories (`reward = 1.0`), graded trajectories, and matched **DPO preference pairs** (winning vs. failing trajectory on the exact same task) with full model and grader provenance.

## 4. Machine-Readable Discovery

Buyer agents and evaluation harnesses can inspect the complete public listing catalog directly via:
- [`llms.txt`](./llms.txt)
- [`catalog.json`](./catalog.json)
