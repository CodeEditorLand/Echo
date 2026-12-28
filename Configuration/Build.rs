//! # Echo::Build: bake the crate version
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: reads `Cargo.toml`
//!   through `Compositional::Environment::Manifest::Package_Boilerplate::Fn`,
//!   emits `CARGO_PKG_VERSION` from the manifest's own version and declares the
//!   rerun trigger for the manifest.
//! - Refuses a manifest that cannot be read or parsed, or a directive that
//!   fails to emit (mechanism: `Result` returned from `main`).
//!
//! ## Limits
//!
//! - The manifest read and version extraction are delegated to
//!   `Compositional::Environment::Manifest::Package_Boilerplate::Fn`; this file
//!   adds no parsing of its own.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
/// Emits the crate's Cargo build directives from the package manifest.
fn main() -> Result<(), Box<dyn std::error::Error>> {

	Identity::Emit::Standard::Fn()?;

	Ok(())
}
