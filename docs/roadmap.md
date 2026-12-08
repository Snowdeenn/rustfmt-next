# Roadmap

1. Foundation — delivered: modular workspace, strict config, CLI, Tree-sitter,
   optional Rustfmt, validated byte edits and atomic output.
2. Vertical alignment — delivered for the requested categories with conservative
   group policies and separate-line candidates.
3. Brace engine — delivered: Allman/KR, per-construction overrides, expression
   blocks, closures, unsafe/async and regressions. Stroustrup is also available;
   GNU/Whitesmiths remain explicitly unsupported.
4. Advanced expressions — delivered for the supported schema: binary positions,
   vertical conditions, operand columns, method chains, list wrapping, trailing
   comments and separately validated integer grouping/case. No optimal-width solver.
5. Local readiness — delivered: stronger protected-region validation, generated
   tests, compiler/corpus tests, benchmarks, deterministic parallel work, editor
   guidance, stable/nightly and cross-platform CI, local binaries and tested
   archives. Publication is deferred at the user's request. Full target-schema
   coverage, extensive deployment feedback and broad corpus coverage remain work.
6. Independent formatter — future: replace remaining Rustfmt layout incrementally,
   a width-constraint solver, incremental/range formatting and possible LSP.

Current limitations are explicit in README.md and features.md; completion of local
phase-5 tooling is not a declaration that all Rust syntax and projects are covered.
