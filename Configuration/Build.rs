//! # Echo::Build: bake the crate version
//!
//! ## What this is
//!
//! Reads `Cargo.toml`, emits `CARGO_PKG_VERSION` from the manifest's own
//! version, and declares the rerun trigger for the manifest.
//!
//! ## What it refuses
//!
//! - A silent manifest: an unreadable or unparsable `Cargo.toml` panics with
//!   the reason, because a binary carrying no version is worse than a failed
//!   build.
//!
//! The manifest read is `Connective::Environment::Package_Boilerplate`, shared
//! by every Element build script.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use Connective::Build::Build;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	Connective::Environment::Package_Boilerplate(&mut Directives)?;

	Directives.Emit()?;

	Ok(())
}
