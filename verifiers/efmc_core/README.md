# `efmc_core` — Zero-Dependency Rust Formal Proof Kernel (`.efm` -> Lean 4.36.0)

This is the standalone, **zero-Cargo-dependency** (`[dependencies]` is empty — pure Rust `std` only) formal proof checker and zero-sorry Lean 4 lowering kernel built by **English for Machines** (`v0.4.0`).

It pairs millisecond Rust checking (`31 ms` vs. `23.8 s` on a 6-proof suite; `24.8×` wall-clock / `~99×` per-core over 4-worker Lean 4 on 68 proofs in [EFM-TR-05](../../reports/05-single-gpu-formal-proof-rlvr.md)) with deterministic, zero-sorry Lean 4.36.0 kernel verification (`#print axioms` rejecting `sorryAx`).

## What It Checks (Zero LLM Judges, `$0.00` Per-Rollout Judge API Cost)

- **Falsification-first evaluation (`src/eval.rs`, `src/checker.rs`):** Immediately rejects false claims with concrete counterexamples (`EFM0101`) and flags vacuous / contradictory hypotheses (`EFM0401`) before wasting compute on proof search.
- **Exact algebraic & cone verification (`src/algebra.rs`):** Deterministic multivariate polynomial normalization, exact ring identities (`by ring`), linear arithmetic (`by linear`), sum-of-squares and non-negative cone certificates (`by sos(...)`), positive multiplier splitting (`by pos_mul(...)`), structural induction (`by induction(...)`), and finite witness checking (`by witness(...)` — Sidon, sum-free, range/length invariants).
- **Statement-signature & witness-bound locking (`src/spec_lock.rs`):** Extracts canonical tokenized signatures of module definitions, witnesses, and theorem/conjecture obligations so a solver cannot weaken or tamper with a theorem statement while keeping valid proofs untouched.
- **Zero-sorry Lean 4.36.0 lowering & kernel verification (`src/lean_emit.rs`, `src/lib.rs`):** Emits standalone Lean 4 source with `#print axioms` on every obligation and optionally invokes the local `lean` binary (`--verify-lean --strict-proven`) to enforce `0 sorryAx`.
- **Zero external crates (`DEPENDENCIES.md`, `tests/dependencies.rs`):** Builds and tests completely offline with zero third-party crates, zero `build.rs`, and zero network fetches — ready for hermetic CI and `no-network` RLVR containers.

## CLI Usage

```bash
efmc check <file.efm> [--json] [--strict-proven] [--lean-out <file.lean>] [--verify-lean]
efmc lint <file.efm> [--json]
efmc emit-lean <file.efm> [-o <file.lean>]
```

## Build & Verify Offline

```bash
cd verifiers/efmc_core
cargo test --locked
cargo build --release --locked
cargo tree
```

For static Linux containers (hermetic `no-network` Harbor / Prime Intellect / River RLVR sandboxes):

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --locked --target x86_64-unknown-linux-musl
```

## Citation & Archival DOI

- **Version 0.4.0 DOI (CERN Zenodo):** [`10.5281/zenodo.25904277`](https://doi.org/10.5281/zenodo.25904277) ([Record](https://zenodo.org/records/25904277))
- **Concept DOI (All Versions):** [`10.5281/zenodo.25904276`](https://doi.org/10.5281/zenodo.25904276)
- Machine-readable citation metadata: [`CITATION.cff`](./CITATION.cff) (ORCID [`0009-0007-4568-3318`](https://orcid.org/0009-0007-4568-3318)).

## License

Dual-licensed under **MIT** ([`LICENSE-MIT`](./LICENSE-MIT)) or **Apache License 2.0** ([`LICENSE-APACHE`](./LICENSE-APACHE)), at your option.
