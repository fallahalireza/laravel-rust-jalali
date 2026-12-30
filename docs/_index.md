---
title: Laravel Rust Jalali
---

Jalali (Solar Hijri) calendar package for Laravel Rust.

## Guides

| Guide | What it covers |
|---|---|
| [Introduction](introduction.md) | Design goals, features and supported calendar range |
| [Installation and setup](installation-and-setup.md) | Requirements, Cargo dependency, provider registration and configuration |
| [Usage](usage.md) | Core `Date`, `DateTime`, `Zone`, calendar helpers, arithmetic, comparisons and errors |
| [Laravel integration](laravel-integration.md) | `Service`, MiniJinja filters, validation rules, translations and Jiff interop |
| [Formatting and parsing](formatting-and-parsing.md) | Pattern tokens, locales, digit scripts, parsing and serialisation |
| [Arithmetic and timezones](arithmetic-and-timezones.md) | Month overflow modes, signed differences and DST semantics |
| [Correctness](correctness.md) | Shared conformance suite, external cross-validation and supported range |
| [Benchmarks](benchmarks.md) | Measured performance against PHP and Go sibling packages |
| [API reference](api-reference.md) | Public modules, types, methods, traits and errors |
| [Testing](testing.md) | Running and understanding the test suite |
| [Releasing](releasing.md) | Release checklist for maintainers |
| [Support us](support-us.md) | How to support the project |
| [Changelog](changelog.md) | Release history |

The normative calendar rules, token definitions and conformance vectors live in
[`spec/SPEC.md`](../spec/SPEC.md).
