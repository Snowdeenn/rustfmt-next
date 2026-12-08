# Contributing

Use stable Rust with the rustfmt and clippy components installed. Run:

```sh
cargo fmt --all -- --check
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

Write documentation in English. Keep safety validations mandatory. Add regression
fixtures for accepted and rejected syntax transformations, and verify idempotence.
Do not advertise options without a working implementation and relevant tests.
Tests that use the backend require `rustfmt +stable`. The phase-2 compiler
regression test also requires rustc on PATH; other preserve/independent-mode
library tests do not invoke an external executable. CI runs the same suite on three OSes.
