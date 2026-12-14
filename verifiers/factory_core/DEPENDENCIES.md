# Dependencies of factory_core

Each crate that factory/core/Cargo.lock may hold is a row here, with the reason it is worth the risk. The test tests/dependencies.rs fails the build when the lockfile holds a crate that is not a row here, a crate from anywhere but crates.io, or a crate without a checksum. A new row is a change to the machine, with a version note.

The core starts with no crates at all. The contract fixes its own decimal rules, so the arithmetic is written by hand in any case. The JSON reader and SHA256 it needs are small, and writing them by hand keeps every build script and every fetch out of CI.

| Crate | Why |
| --- | --- |
