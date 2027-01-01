//! # Echo::Boundary::Report: the product-plane boundary report
//!
//! ## Contract
//!
//! - `Fn(EchoRoot) -> Result<Summary::BoundarySummaryType, String>`: delegates
//!   to `Common::Boundary::Report_With(EchoRoot, true)` (silent-null scan
//!   enabled).
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST.

/// Builds the boundary report for `EchoRoot`.
pub fn Fn(EchoRoot: &Path) -> Result<Summary::BoundarySummaryType, String> {
	Common::Boundary::Report_With(EchoRoot, true)
}

use std::path::Path;

use super::Summary;
