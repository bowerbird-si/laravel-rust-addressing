# laravel-rust-addressing

Rust port of [`galahad/laravel-addressing`](https://github.com/glhd/laravel-addressing) and [`commerceguys/addressing`](https://github.com/commerceguys/addressing) for Laravel for Rust and standalone Rust.

Work with 256 countries in 148 Unicode CLDR v48 locales, 206 country address formats, 549
hierarchical subdivision groups, HTML and Universal Postal Union formatters, shipping zones, and
seven Laravel validation rules with JSON dropdown routes. The embedded data tables compile into
`laravel-rust-addressing-core` with no runtime filesystem access. [Dataset attribution](../NOTICE).

| If you want to… | Read |
| --- | --- |
| Install the crate and run your first lookup and formatter | [Getting started](getting-started.md) |
| Format display addresses, UPU shipping labels and zones | [Formatting and zones](formatting-and-zones.md) |
| Use the 7 Laravel validation rules, messages and JSON routes | [Validation and routes](validation-and-routes.md) |
| Build complete address-form, shipping and dropdown flows | [Cookbook](cookbook.md) |
| Map PHP classes, rules, routes and exceptions to Rust | [Migrating from PHP](migrating-from-php.md) |
| Diagnose lookup errors, locale fallbacks and Belgian postcodes | [Troubleshooting](troubleshooting.md) |

Community package, not affiliated with Laravel.
