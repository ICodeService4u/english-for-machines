//! The core of the task factory. ops/aqc_patch2.md is the spec, and scripts/aqc/CONTRACT.md holds the meaning of
//! every check, value, step, draw, and scan. Where this code and the contract differ, the contract wins.

/// The contract version this core meets. It must equal the version in scripts/aqc/CONTRACT.md.
pub const CONTRACT_VERSION: u32 = 15;

/// The exit code of a command that passed.
pub const EXIT_PASS: i32 = 0;
/// The exit code of a gate, a rule, or a grade that failed.
pub const EXIT_FAIL: i32 = 1;
/// The exit code when the input could not be read.
pub const EXIT_UNREADABLE: i32 = 2;

pub mod dec;
pub mod json;
pub mod re;
pub mod sha256;
pub mod draw;
pub mod units;
pub mod grammar;
pub mod mail;
pub mod working;
pub mod grade;
pub mod build;
pub mod gate;
pub mod seed;
pub mod surface;
pub mod attest;
pub mod floor;
pub mod evidence;
pub mod review;
pub mod accept;
pub mod vary;
pub mod tier;
pub mod apps;
