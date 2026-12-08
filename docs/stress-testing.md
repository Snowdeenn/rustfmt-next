# Custom CLI stress tests

Requires Python 3.11+, Cargo and a built/installed rustfmt-next. The script uses
only Python's standard library. Run from the formatter repository:

```sh
python3 scripts/test-formatting.py /home/snowdeen/Dev/projects/prism
```

To select a build explicitly:

```sh
python3 scripts/test-formatting.py /home/snowdeen/Dev/projects/prism \
  --binary ./target/release/rustfmt-next \
  --output ./reports/prism-custom
```

Use --config PATH to supply another stress template, --jobs N to bound concurrent
per-file test processes, --timeout SECONDS to bound a command, or --quick to skip
the per-file matrix. Each derived formatter profile independently uses four CLI
workers, except the serialized profile. The template is
[tests/configs/prism-stress/rustfmt-next.toml](../tests/configs/prism-stress/rustfmt-next.toml).
It deliberately combines 72-column limits, tight alignment padding, mixed typed
locals, groups across blank lines/multiline values, per-construction brace styles,
tall argument/parameter lists, vertical chains/conditions, integer regrouping and
trailing comments. These settings are intended to expose interactions, not to
promise a hard width limit or recommend a daily formatting style.

Four profiles are generated structurally from that template:

| Profile | Difference |
| --- | --- |
| native-parallel | Native passes, parallel CLI workers |
| native-serial | Identical rules, serial CLI workers |
| rustfmt | Same demanding rules with Rustfmt preprocessing |
| crlf-tabs-trailing | Native rules with CRLF, hard tabs and trailing binary operators |

Each profile gets a temporary project copy and its own rustfmt-next.toml. VCS,
build and cache folders are omitted. Source symlinks are not followed or formatted.
The script does not add/replace a configuration or format source in the original
project. It hashes all regular original source/config files and checks them again.
An external edit during the run will be reported as a failed integrity check.

The batch covers --print-config, --all --check, --all --diff and --all writes. A
successful write is followed by check, another write, empty diff and cargo fmt-next
verification. Failed batch writes must leave the entire copy unchanged. Each Rust
file also runs through --stdout and then --stdin with byte-exact second output;
CRLF is retained during capture. Serial/parallel results are compared. Cargo's
external subcommand receives a private copy of the selected formatter executable.

Reports include report.json, report.md, configs/<profile>/rustfmt-next.toml and
per-command stdout/stderr logs. Temporary copies are retained for diagnosis;
their paths are recorded in the report. Nothing is published or installed.

The script exits 1 if it finds formatting/validation/non-idempotence failures,
timeouts or divergent serial/parallel results. Individual initial --check/--diff
commands may return 1 merely because formatting changes are needed; that is normal
and is not classified as a formatter failure. This campaign does not compile Prism.
A separate compiler/test run is needed before accepting formatted application code.

The harness itself has been exercised on a small Cargo fixture where all four
profiles succeed, including writes, cargo integration and second-pass checks.
The initial Prism campaign exposed non-convergence, CRLF comment-boundary errors
and backend comma rewrites. Regression fixes are covered by formatter tests;
rerun this script to verify the current build and inspect the generated report.
The report under reports/prism-custom records the original failures, while
reports/prism-fixed records the corrected-build campaign.
