# Dependencies of `efmc_core`

Each external crate that `Cargo.lock` may hold is listed in the table below. The test `tests/dependencies.rs` fails the build if `Cargo.lock` contains any crate not listed here, any crate from a source other than `crates.io`, any crate without a 64-character checksum, or any `build.rs` script.

`efmc_core` starts and ships with **zero external crates** — pure Rust `std` only. The lexer, parser, exact polynomial/SOS algebra engine, counterexample evaluator, statement-signature lock, JSON formatter, and Lean 4.36.0 code emitter are all written without third-party dependencies so `cargo test --locked` and `cargo build --release --locked` run completely offline in hermetic CI and RLVR containers.

| Crate | Why |
| --- | --- |
