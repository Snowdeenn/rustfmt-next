# Feature status

| Feature | Status |
| --- | --- |
| Edition 2024, stable Rust, reusable libraries, CLI/Cargo subcommand | Implemented |
| Typed TOML, defaults, discovery, overrides, help/reference, five presets | Implemented for the supported schema |
| Local/constants/statics/parameters/named fields/initializers/assignments/discriminants/match alignment | Implemented |
| Mixed typed groups, scope/comment/blank-line boundaries, width/padding limits | Implemented; relaxed scope/comment boundaries rejected |
| Allman, KR, Stroustrup, Preserve by construction | Implemented |
| GNU, Whitesmiths | Recognized and rejected; not implemented |
| Function/method/type/trait/module/extern/loop/match/struct/closure/unsafe/async/const/anonymous braces | Implemented and regression tested |
| Leading/trailing binary operators, fixed/aligned indentation, if spacing, vertical conditions | Implemented |
| Operand columns within one expression, method/field/await chains, list wrapping | Implemented; parentheses and commas retained |
| Trailing comments, integer case/grouping, suffix/value validation | Implemented |
| Comment contents, strings, macros, custom/skip attributes, nested off/on regions | Protected byte-for-byte |
| Built-in repr/cfg/etc. attributes | Attribute text opaque; containing item can be formatted |
| Optional isolated stable/nightly Rustfmt backend | Implemented; both tested locally |
| Protected-range, strict-token, numeric-specific and fixed-point validation | Implemented; not proof of semantic equivalence |
| Atomic per-file output, batch prevalidation, ignored paths | Implemented; filesystem metadata/concurrent-writer limits apply |
| Parallel file processing and per-thread parser reuse | Implemented |
| Golden/property/compiler/corpus/CLI/parallel regressions | Implemented |
| Criterion benchmark | Measured locally; see performance.md |
| Linux/Windows/macOS CI, nightly backend job, local archive verification | Configured; CI platforms not run remotely here |
| VS Code/rust-analyzer, Neovim, Helix, Zed, RustRover, Emacs, hooks/CI guidance | Supplied; live editor sessions not tested |
| Local release binaries and .crate archives | Built and locally verified |
| Registry publication | Deliberately postponed by the user |
| Import sorting, comment reflow, full target schema, optimal-width solver, range/LSP formatting | Deferred; unsupported keys/values rejected |

See the README and configuration reference for detailed limitations. Phase-5
local tooling is delivered; broad production deployment and publication remain
future evaluation steps rather than claims of universal correctness.
