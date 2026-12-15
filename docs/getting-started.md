# Getting started

Install `laravel-rust-addressing` or `laravel-rust-addressing-core`, register the service provider, and format your first address.

## Prerequisites

- Rust 1.99 or newer (edition 2024).
- `laravel-rust` 0.3 when using the Laravel adapter (`laravel-rust-addressing`). The core crate
  (`laravel-rust-addressing-core`) has no framework dependency.

## Install

Add the adapter crate to your `Cargo.toml`:

```toml
[dependencies]
laravel-rust-addressing = { git = "https://github.com/bowerbird-si/laravel-rust-addressing" }
```

If your application does not use Laravel for Rust, depend on the core crate instead:

```toml
[dependencies]
laravel-rust-addressing-core = { git = "https://github.com/bowerbird-si/laravel-rust-addressing" }
```

## First lookup and format

Create an `Addressing` handle, look up Belgium (`BE`), build a synthetic `Address`, and format it
for display and for international mailing:

```rust
use laravel_rust_addressing::core::{Address, DefaultFormatOptions, PostalLabelFormatOptions};
use laravel_rust_addressing::{Addressing, PostalCodeRule};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addressing = Addressing::new();
    let belgium = addressing.country_or_fail("be")?;
    println!("{} ({})", belgium.name(), belgium.country_code());

    let address = Address::default()
        .with_country_code(belgium.country_code())
        .with_given_name("Jane")
        .with_family_name("Van Placeholder")
        .with_address_line1("99 Example Street")
        .with_postal_code("1000")
        .with_locality("Brussels");

    let mut display = DefaultFormatOptions::default();
    display.html = false;
    println!(
        "{}",
        addressing.default_formatter().format(&address, &display)?
    );

    let mut label = PostalLabelFormatOptions::default();
    label.origin_country = "US".into();
    println!(
        "{}",
        addressing.postal_label_formatter().format(&address, &label)?
    );

    let valid = PostalCodeRule::new().passes(&addressing, "1000", Some("BE"), None);
    assert!(valid);
    Ok(())
}
```

## Laravel for Rust setup

Register `AddressingServiceProvider` in your application builder:

```rust
use laravel::Application;
use laravel_rust_addressing::AddressingServiceProvider;

fn configure() -> laravel::foundation::ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(AddressingServiceProvider);
    })
}
```

This registers:

- `AddressingConfig` (reads `ADDRESSING_ROUTES_ENABLED`, `ADDRESSING_ROUTES_PREFIX`, `APP_LOCALE`
  and `APP_FALLBACK_LOCALE`).
- The `Addressing` singleton in the service container (injectable via `Inject<Addressing>` or
  resolved via async helpers such as `laravel_rust_addressing::country("BE").await`).
- The JSON routes `GET /galahad/addressing/countries` and
  `GET /galahad/addressing/countries/{country_code}/administrative-areas` when `routes_enabled` is
  `true`.

## Next

- Read [Formatting and zones](formatting-and-zones.md) for local formats, UPU labels, subdivisions
  and zone matching.
- Read [Validation and routes](validation-and-routes.md) for all seven validation rules and HTTP
  endpoint payloads.
- Read the [Cookbook](cookbook.md) for end-to-end recipes.
