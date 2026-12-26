//! # Echo::Boundary::Scan::Deps_Of: forbidden dependency names in a manifest
//!
//! ## Contract
//!
//! - `Fn(Manifest) -> Vec<String>`: delegates to
//!   `Common::Boundary::Scan::Deps_Of::Fn`.
//!
//! ## Limits
//!
//! - Reads the manifest text only; no Cargo invocation.

/// Forbidden dependency names declared in a Cargo manifest.
pub fn Fn(Manifest:&str) -> Vec<String> {

	Common::Boundary::Scan::Deps_Of::Fn(Manifest)
}
