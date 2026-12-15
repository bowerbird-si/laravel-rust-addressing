//! Rust port of galahad/laravel-addressing: TODO: one sentence on what laravel-rust-addressing does.
//!
//! Upstream: <https://github.com/glhd/laravel-addressing>
//!
//! ```
//! assert_eq!(laravel_rust_addressing::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]
/// Framework-free equivalents of the `CommerceGuys\Addressing` package.
pub use laravel_rust_addressing_core as core;

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_addressing::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
