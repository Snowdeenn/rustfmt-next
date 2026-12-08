# Performance

Reproduce with stable Rust, the committed Cargo.lock and:

```sh
cargo bench -p rustfmt-next-core --bench formatting -- --quick
```

Criterion benchmarks the systems preset with Rustfmt disabled and includes
validation/fixed-point work. Generated functions have 100 or 1000 pairs of let
bindings, separated into alignment groups. The quick mode is a smoke measurement,
not a statistically rigorous cross-machine performance claim.

Initial local Linux measurements (stable rustc 1.100.0, optimized build):

| Statement pairs | Time | Throughput |
| --- | --- | --- |
| 100 | about 20.3 ms | about 210 KiB/s |
| 1000 | about 213 ms | about 218 KiB/s |

This sample scales roughly linearly; repeated parsing/validation dominates.
Criterion's complete local reports live under target/criterion. Parser reuse,
source-order cursor traversal, sorted protected-range searches and batched edits
avoid unnecessary setup or quadratic group planning. More complex optimizations
need a larger corpus and measurements first.

CLI parallelism uses independent files, defaulting to up to eight available CPUs.
Serial and parallel output/error order are tested to match. Rustfmt subprocesses
are more expensive and depend on the selected installed toolchain. Peak memory
includes all inputs/candidate outputs because batch prevalidation precedes writes.
No hostile-input resource or subprocess-time limit is promised.
