# rustfmt-next

A conservative Rust Edition 2024 formatter for systems and graphics code.
Phases 1–4 and the local tooling of phase 5 are implemented. Publication is
intentionally deferred while the formatter is tested locally.

Supported native passes include Allman/KR/Stroustrup braces, vertical alignment,
binary operators and conditions, operand columns, method/await chains, list
wrapping, trailing comments and integer grouping/case. Rustfmt is an optional
preprocessor. This is still a young formatter: read the limitations below.

## Development Status

**Experimental — Active Development**

rustfmt-next is currently undergoing extensive real-world testing on systems programming, graphics, and low-level Rust projects.

The project is publicly available for evaluation, but official releases and crates.io publication are intentionally postponed until formatting correctness, performance, and configuration stability have been sufficiently validated.

Use at your own risk. Breaking changes may occur before the first stable release.

## Build and try locally

Requires stable Rust with Cargo, rustfmt and clippy. Tree-sitter also requires a
working C compiler. No external service or account is required.

```sh
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo run -p rustfmt-next --bin rustfmt-next -- --help
cargo run -p rustfmt-next --bin rustfmt-next -- --stdout path/to/file.rs --preset systems
cargo run -p rustfmt-next --bin rustfmt-next -- --check src/
```

Use --stdout or --diff to review changes before choosing in-place formatting.
--backend-rustfmt false runs only native passes. `cargo build --release --bins`
creates local rustfmt-next and cargo-fmt-next binaries in target/release.
Optionally install locally with `cargo install --path crates/formatter-cli --locked`.
This does not publish anything.

```sh
rustfmt-next src/main.rs
rustfmt-next --diff src/
rustfmt-next --stdin < src/main.rs
rustfmt-next --stdin --stdin-filepath src/main.rs < /tmp/unsaved.rs
rustfmt-next --config-path rustfmt-next.toml --check
rustfmt-next --preset systems --backend-rustfmt false --stdout src/main.rs
rustfmt-next --init
rustfmt-next --print-config
rustfmt-next --explain-config
rustfmt-next --list-presets
cargo fmt-next --all --check --threads 4
```

Presets are default, systems, gpuopen, compact and preserve. Explicit TOML options
win over preset defaults, and dedicated CLI overrides win last. The repository
configuration selects systems; --preset alone does not remove its explicit options.
Use an empty config file with --config-path to evaluate a pristine preset.

With no paths, all Rust files under the working directory are visited. --all
uses the Cargo workspace root, even from a member. Traversal respects .gitignore,
.rustfmt-nextignore, hidden paths, target and .git. Explicit files override ignore
rules; symlinks are refused. Diagnostics/diffs are deterministic across worker
counts, and every file in a batch is validated before the first write.

Exit codes: 0 success, 1 differences in check/diff mode, 2 configuration/argument
error, 3 syntax rejected by the parser, 4 validation/backend failure, 5 I/O failure.
Stdin/stdout modes emit code only on stdout; diagnostics go to stderr.

## Safety and current limitations

Each changing pass validates syntax, significant tokens and protected bytes.
The backend validator permits optional trailing commas in import, call-argument,
function-parameter, array-expression and named struct initializer/pattern lists; tuple commas remain significant.
Only the numeric pass may change integer separators/case, with a separate
radix/digit/suffix comparison. Parentheses, punctuation, evaluation order,
comments and literal text are retained. The complete pipeline must reach a fixed
point within four iterations; otherwise output is rejected. These are conservative
safeguards, not formal proof of semantic equivalence.

Macros are opaque. rustfmt::skip, unknown/procedural attributes and off/on regions
are protected byte-for-byte. Common built-in attributes such as repr/cfg remain
opaque while their items can be formatted. Native passes can format the rest of
a file containing protected regions; Rustfmt preprocessing is disabled for that
whole file. Derives made only of standard traits (Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash) permit native item formatting. Other derives and cfg_attr remain conservatively protected.

Rustfmt output is checked strictly: a changed comma outside those explicit list contexts, removed
parentheses or changed literal/comment can cause rejection. Use native-only mode
for those inputs. The backend uses an isolated working directory/config, stdin
and concurrent pipe draining, and never receives an original file path.

Tree-sitter rejects some valid Rust, notably a final comma in closure parameters.
The tool returns an error and keeps the file. Alignment operates on separate-line
candidates; tall lists are explicit layout rules. Gaps containing comments and
unbreakable/opaque text may retain lines beyond max_width. Floating point/octal
normalization, import sorting, comment rewriting, GNU/Whitesmiths indentation,
full target-schema coverage and incremental/range formatting remain unsupported.
Unsupported settings are rejected rather than ignored.

Per-file writes use same-directory temporary files, retained permissions, sync,
a final source-content check and atomic replacement where supported. There is no
multi-file transaction or protection from a concurrent writer after that check.
Replacement does not retain hard links, ownership, ACLs or extended attributes.
Avoid concurrent formatting. Backend timeouts and hostile-input resource limits
are not implemented; this is not a sandbox for untrusted source or executables.

## Validation and local distribution

- Unit, integration, golden, generated-property and idempotence tests.
- Original and transformed regression fixtures compiled with rustc.
- Small, licensed Vulkan/allocator regression corpus; not whole-project coverage.
- Stable and nightly backend tests, Criterion benchmarks, deterministic parallel tests.
- Linux/Windows/macOS CI configured; only Linux is exercised in this workspace.
- Four local .crate archives, with a script that builds and tests extracted archives.

```sh
cargo test -p rustfmt-next-core --test release_checks nightly_backend -- --ignored
cargo bench -p rustfmt-next-core --bench formatting -- --quick
python3 scripts/verify-packages.py
```

[Configuration](docs/configuration.md) · [Editors](docs/editors.md) ·
[Features](docs/features.md) · [Architecture](docs/architecture.md) ·
[Stress tests](docs/stress-testing.md) · [Performance](docs/performance.md) · [Local testing](docs/local-testing.md) ·
[Roadmap](docs/roadmap.md) · [Changelog](CHANGELOG.md)

Licensed under MIT OR Apache-2.0. No package has been published by this work.
