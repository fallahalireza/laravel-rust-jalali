# Benchmarks

Cross-language performance of the Rust core compared with the PHP and Go sibling packages
on identical inputs. Results were measured on **2026-12-30**.

## Environment and method

- 2 vCPU container on an AMD Ryzen 9 9950X host, 3.8 GB RAM, Ubuntu 26.04 LTS
- Rust 1.99.0 (release profile, `lto = "thin"`, `strip = true`), Go 1.27.5, PHP 8.5.4
- Dataset: **100,000 deterministic dates** shared by all three implementations
- Median of 5 timed runs after a warm-up run
- **Integrity:** each operation produced the identical output checksum `53,060,382` in
  PHP, Go and Rust

## Results

Nanoseconds per operation; lower is better. Bold marks the fastest implementation.

| Operation | PHP (CLI, no opcache) | PHP (opcache+JIT) | Go 1.27 | Rust 1.99 |
|---|---:|---:|---:|---:|
| Gregorian → Jalali | 2151.8 ns | 887.3 ns | 54.8 ns | **36.4 ns** |
| Jalali → Gregorian | 1615.8 ns | 518.0 ns | 35.9 ns | **24.7 ns** |
| `format` | 3456.3 ns | 2185.7 ns | 846.6 ns | **206.4 ns** |
| `parse` | 3379.1 ns | 2573.4 ns | 303.0 ns | **80.1 ns** |
| `addMonths` | 705.4 ns | 385.5 ns | **5.6 ns** | 8.1 ns |
| `addDays` | 3078.4 ns | 1147.8 ns | 70.0 ns | **58.8 ns** |

Observations:

- Rust is fastest overall: about **24x faster than JIT-enabled PHP** for conversion,
  **10.6x faster for formatting** and **32x faster for parsing**; it is slightly slower
  than Go only for `addMonths` (8.1 ns vs 5.6 ns, effectively tied).
- Compared with Go, Rust leads by 4.1x for `format`, 3.8x for `parse`, about 1.5x for
  conversions and 1.2x for `addDays`.
- All three packages implement the same specification and produce identical output.

## PHP comparison against Morilog and Verta

The PHP sibling package was separately benchmarked against `morilog/jalali` 3.5.0 and
`hekmatinasser/verta` 9.3 under production-like opcache settings. In short, with opcache
on and JIT off, PHP's core operations were 1.9x–18.7x faster than Verta and 3.8x–134x
faster than Morilog; all outputs matched hashes for every operation. See
`docs/benchmarks.md` in `fallahalireza/laravel-php-jalali` for the full tables and notes
(including a known Morilog `addMonths` month-end discrepancy).

## Reproduce the Rust benchmark

The harness lives in `examples/benchmark.rs` and uses the same deterministic 100,000-date
dataset and operations as the PHP and Go harnesses:

```bash
cargo run --release --example benchmark
```

## Caveats

These are micro-benchmarks on one server; absolute numbers depend on CPU, compiler version,
optimization profile and system load. Compare ratios rather than raw absolute numbers across
machines, and note that application-level database, network and framework costs dominate
typical request workloads. The example is a standalone loop rather than a statistical
benchmarking framework such as Criterion; the median of 5 runs is used to reduce noise.
