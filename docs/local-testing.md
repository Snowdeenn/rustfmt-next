# Local testing and distribution

Nothing is published. All artifacts stay in the local target directory.

```sh
cargo fmt --all -- --check
cargo build --workspace --locked
cargo test --workspace --locked
cargo test -p rustfmt-next-core --test release_checks nightly_backend -- --ignored
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build -p rustfmt-next --release --bins --locked
python3 scripts/verify-packages.py
```

The nightly check requires an installed nightly toolchain with rustfmt. Normal
tests use stable. Property tests use 64 generated cases per property; CI sets
PROPTEST_RNG_SEED=20261208 for reproducibility. The licensed corpus contains small
unmodified ash and allocator-api2 files, with exact versions and licenses under
the core package's tests/corpus directory. Compiler checks cover selected original
and formatted examples, not a proof of semantic equivalence for arbitrary input.

Try --stdout, --diff and --check on copies of real project files before in-place
formatting. Add golden inputs/vendor files to .rustfmt-nextignore. Explicit file
arguments intentionally bypass ignores. Review all validation failures; use
--backend-rustfmt false if Rustfmt's token rewrites trigger rejection.

Local archives are target/package/rustfmt-next{,-config,-parser,-core}-0.1.0.crate.
The verification script packages without uploading, extracts sealed archives into
a temporary workspace, patches only the dependency source locations to the other
extracted packages, then builds and runs their tests offline. This also avoids a
Cargo 1.100.0 temporary-registry hash error seen with direct workspace package
verification. Archive source code is not patched. Local metadata may still warn
that repository/homepage URLs are unset; those can be chosen before any future
publication. Package identifiers use the rustfmt-next prefix; no registry name
ownership or availability has been claimed or checked.

The phase-5 CI file runs stable on Linux/Windows/macOS, a separate nightly backend
check, optimized compilation/benchmark compilation and offline archive checks.
Only the current Linux workspace has actually executed these checks here.
