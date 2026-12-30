# Installation and setup

```toml
[dependencies]
laravel-rust-jalali = "0.1"
```

Register the package provider:

```rust
use laravel_rust_jalali::service_provider;

Application::configure().with_providers(|providers| {
    providers.add(service_provider());
});
```

Requires Rust 1.99+ and `laravel-rust >=0.7.0, <1.0`.
