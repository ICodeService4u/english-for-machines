# `factory_core` — Zero-Dependency Rust Verifier for Enterprise & Science Records Environments

This is the standalone, **zero-Cargo-dependency** (`[dependencies]` is empty — pure Rust `std` only) deterministic verifier and simulated multi-app engine powering all **627 open-source Records tasks** on Harbor Hub (`icodeservice4u/efm-records`).

> **Scope note:** `factory_core` is strictly the Records Room 1 (file-desk) and Room 2 (multi-app) verifier. Our zero-dependency Rust formal proof kernel (`efmc_core`, `.efm` -> Lean 4.36.0) is open-sourced alongside it in [`verifiers/efmc_core/`](../efmc_core/). Multimodal 4K schematic environments (`mme-grader`) and adversarial minimax game engines use separate verifiers.

## What It Checks (Zero LLM Judges)

- **Exact fixed-point arithmetic (`src/dec.rs`):** Hand-written arbitrary-precision decimal parser & comparator with zero IEEE-754 floating-point drift, currency/percent/unit normalization (`src/units.rs`), and strict tolerance checking.
- **Cryptographic workspace integrity (`src/sha256.rs`, `src/accept.rs`):** Hand-written SHA-256 verification of both the frozen task surface and canonical reference bundles before grading.
- **Deterministic reply & artifact grading (`src/grade.rs`, `src/working.rs`, `src/mail.rs`):** Parses structured replies, verifies workspace edits, generated reports, and file deliverables, and checks both strict reference pass (`1.0`) and untouched-desk fail (`0.0`).
- **Hermetic multi-app state engine (`src/apps.rs`):** Executes and verifies deterministic state transitions across simulated enterprise/lab apps (CRM, ledger, ERP, LIMS, inventory, ticketing, compliance) with zero external databases or network access.
- **Pre-ship anti-leak & mechanical gates (`src/gate.rs`, `tests/dependencies.rs`, `tests/leak_scan.rs`):** Asserts zero third-party crates in `Cargo.lock` and checks for surface/reference contamination.

## Build & Verify Locally

```bash
cargo test --locked
cargo build --release --locked
```

For static Linux containers (used in Harbor Hub's tamper-proof `verifier.environment_mode = "separate"`):

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --locked --target x86_64-unknown-linux-musl
```

## Citation & Archival DOI

- **Version 0.1.0 DOI (CERN Zenodo):** [`10.5281/zenodo.25904279`](https://doi.org/10.5281/zenodo.25904279) ([Record](https://zenodo.org/records/25904279))
- **Concept DOI (All Versions):** [`10.5281/zenodo.25904278`](https://doi.org/10.5281/zenodo.25904278)
- Machine-readable citation metadata: [`CITATION.cff`](./CITATION.cff) (ORCID [`0009-0007-4568-3318`](https://orcid.org/0009-0007-4568-3318)).

## License

Licensed under the **Apache License 2.0** ([`LICENSE`](./LICENSE)), matching the Kaggle `efm-records` distribution. Copy it, fork it, and stop using LLM judges on deterministic tasks.
