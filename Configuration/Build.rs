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
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]
/// Emits the crate's Cargo build directives from the package manifest.
fn main() -> Result<(), Box<dyn std::error::Error>> {
	Identity::Emit::Standard::Fn()?;

	Ok(())
}
