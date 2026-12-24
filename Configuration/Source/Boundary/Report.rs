//! # Echo::Boundary::Report: the product-plane boundary report
//!
//! ## Contract
//!
//! - `Fn(EchoRoot) -> Result<Summary::Type, String>`: delegates to
//!   `Common::Boundary::Report_With(EchoRoot, true)` (silent-null scan enabled).
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST.

use std::path::Path;

use super::Summary;

/// Builds the boundary report for `EchoRoot`.
pub fn Fn(EchoRoot:&Path) -> Result<Summary::Type, String> {
	Common::Boundary::Report_With(EchoRoot, true)
}
