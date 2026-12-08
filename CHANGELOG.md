# Changelog

## Unreleased — Local evaluation through phase 5

- Fix Allman blocks nested in call arguments, repair existing multiline argument
  indentation, and keep fitting single receiver.method heads inline in Auto mode.


- Make Auto list layout compact existing multiline lists when they fit the width;
  normalize old parameter column padding when parameter alignment is disabled.
- Permit field/body formatting under standard-only derives while preserving
  custom/procedural derives, skip directives and attribute text.


- Fix stress-test non-convergence using structural indentation for nested lists
  and closures, without increasing the four-pass stabilization limit.
- Treat a line comment's CRLF terminator separately from its payload and avoid
  accumulating CR bytes when a later pass reflows that whitespace.
- Extend the backend's optional-final-comma rule to call arguments, function
  parameters, array expressions and named struct initializers/patterns. Tuple/type/macro and other comma tokens
  remain strict, with positive and negative regression tests.


- Add original/candidate line and column diagnostics for token and protected-region
  validation failures, with regression tests. Run a 234-command, 50-file Prism
  battery; its initial backend comma rejections motivated the explicit safe-list
  extension above (without blanket punctuation removal).

- Accept optional trailing import commas through a dedicated Rustfmt fingerprint;
  keep native passes, tuples and protected/macro contents strict. Add a Prism import
  regression that verifies second-pass stability.

- Implement Allman/KR/Stroustrup placement by construction, including closures,
  expression/unsafe/async/const blocks and regression coverage.
- Add leading/trailing operators, vertical conditions/if spacing, operand columns,
  chains, tall/auto lists, trailing comments and validated integer grouping/case.
- Supply default/systems/gpuopen/compact/preserve presets and typed advanced options.
- Preserve precise skip/custom-attribute/off-on regions and opaque tokens; format
  surrounding source, bypassing Rustfmt when protection requires it.
- Strengthen protected-content/numeric validation and bounded fixed-point checks.
- Add deterministic parallel file processing, parser reuse, cursor traversal,
  .rustfmt-nextignore and editor virtual-path/edition support.
- Add generated tests, compiler/real-world licensed corpus checks, stable/nightly
  backend tests, Criterion measurements, editor docs and multi-platform CI.
- Prepare local release binaries and self-contained archives with offline build/test
  verification; package identifiers use the rustfmt-next prefix. No publication.

## Earlier foundation and alignment

- Modular edition-2024 workspace, strict TOML/discovery/CLI overrides and config commands.
- CLI/Cargo commands, check/diff, stdin/stdout, ignored-file traversal and atomic output.
- Tree-sitter parsing, UTF-8 edits, conservative tokens, protected code and idempotence.
- Alignment of locals/constants/statics, named parameters/fields/initializers,
  assignments, discriminants and match arms, with typed/mixed/group-width policies.

Unsupported syntax/styles/options and operational limits remain documented explicitly.
