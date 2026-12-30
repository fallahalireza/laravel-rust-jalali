# Installation and setup

## Requirements

- Rust 1.99+ (see `rust-toolchain.toml`; edition 2024)
- Laravel Rust `laravel-rust >=0.7.0, <1.0` with the `minijinja` feature

## Add the dependency

```toml
[dependencies]
laravel-rust-jalali = "0.1"
```

The crate enables `laravel = { package = "laravel-rust", default-features = false,
features = ["minijinja"] }` and `spatie-laravel-package-tools` internally.

## Register the package provider

```rust
use laravel_rust_jalali::service_provider;

Application::configure()
    .with_providers(|providers| {
        providers.add(service_provider());
    });
```

`service_provider()` builds a `spatie_package_tools::Package<Config>` named `"jalali"`
that discovers configuration, registers the `Service` singleton, adds MiniJinja filters
and loads embedded translations.

## Configuration

Environment variables:

```ini
JALALI_LOCALE=fa-IR    # fa-IR | fa-AF | en
JALALI_DIGITS=latin    # latin | persian | arabic
```

`Config` is a Laravel Rust config section derived with `#[derive(Section)]`:

```rust
pub struct Config {
    pub locale: String, // default "fa-IR"
    pub digits: String, // default "latin"
}
```

Application configuration can override the environment values after discovery:

```rust
use laravel_rust_jalali::Config;

Application::configure()
    .with_config(|config, _| {
        let jalali = config.section_mut::<Config>();
        jalali.locale = "fa-IR".to_string();
        jalali.digits = "persian".to_string();
    });
```

Invalid locale or digit values cause `Service::from_config` to return an error; the
package maps it to a Laravel error during container resolution. The MiniJinja filters and
`Service::default()` fall back to `fa-IR` / Latin digits if the configured values are
invalid, so misconfiguration never panics.

## Verify the installation

```rust
use laravel_rust_jalali::{Date, Digits};

fn main() -> laravel_rust_jalali::Result<()> {
    let date = Date::new(1403, 1, 1)?;

    assert_eq!(date.to_string(), "1403-01-01");
    assert_eq!(date.to_date_string(), "2024-03-20");
    assert_eq!(
        Date::from_gregorian(2024, 3, 20)?.to_string(),
        "1403-01-01"
    );
    assert_eq!(
        date.format("yyyy/MM/dd", "fa-IR", Digits::Persian)?,
        "۱۴۰۳/۰۱/۰۱"
    );

    Ok(())
}
```

See [Laravel integration](laravel-integration.md) for the service, filters, validation
rules and Jiff conversions.
