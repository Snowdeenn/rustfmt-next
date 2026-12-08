# Architecture

Four packages preserve a small dependency graph. rustfmt-next-config provides
typed settings/presets/reference; rustfmt-next-parser provides Tree-sitter,
protected ranges and fingerprints; rustfmt-next-core provides passes/validation;
rustfmt-next installs both CLI binaries. Rust library names remain formatter_config,
formatter_parser and formatter_core for compatibility with the earlier workspace.

The deterministic pipeline is input parse, optional isolated Rustfmt, braces,
list wrapping, integer normalization, declaration/field/operator alignment,
binary/condition/chain/operand layout, trailing comments and explicit whitespace
normalization. A fixed point must be reached within four iterations; cycles and
non-convergence fail before output. Each changing pass reparses and validates.
Parentheses and significant token order are preserved. Numeric normalization is
the sole token exception and checks unchanged radix, exact ungrouped digit sequence
and type suffix. It does not authorize import sorting or general AST rewrites.

Text edits refer to original UTF-8 byte ranges for one pass. They are sorted,
checked for invalid boundaries/overlap/ambiguous insertions, and applied in one
forward construction. Sorted merged protected ranges use binary-search overlap
checks. Nodes are traversed in source order without recursive tree rebuilding;
parsers are reused per thread. Groups only use compatible direct syntax siblings.
Unicode display widths and configured tab stops determine padding columns.

Opaque macros/literals/comments/attributes retain exact bytes. Skip/custom
attributes protect their following item. Nested off/on directives protect full
intervals, and unmatched off protects to EOF. Common built-in attributes permit
native passes around unchanged attribute text. Files with opaque syntax bypass
Rustfmt, while native edits are checked against their precise protected ranges.
Protected contents are compared again after each transformation.

Rustfmt reads stdin in an isolated temporary directory with an explicit config.
Its pipes are drained while input is fed, avoiding large-file pipe deadlocks.
No original source path is supplied. Strict token checks can reject harmless
Rustfmt rewrites, intentionally preserving safety over coverage.

The CLI reads configuration and input before scheduling. Rayon pools honor each
file's worker setting. Results are collected by sorted path index, so errors and
diffs are deterministic. The entire batch is validated before same-directory
atomic per-file replacements. This is not a multi-file transaction.

Tests cover golden output, generated properties, compiler-checked examples,
a small licensed real-world corpus and stable/nightly backends. Benchmark data
and limitations are documented separately. There is no regex-based source
reconstruction and no unsafe Rust in the formatter implementation.
