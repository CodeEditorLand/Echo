//! # Echo::Boundary::Check: the hard boundary gate
//!
//! ## Contract
//!
//! - `Fn(EchoRoot) -> Result<String, String>`: delegates to
//!   `Common::Boundary::Check_Named(EchoRoot, "echo", true)`; returns the exact
//!   counts when green and refuses as `echo_boundary refused: <detail>`.
//!
//! ## Limits
//!
//! - Runs the silent-null scan; text-only.

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
pub fn Fn(EchoRoot:&Path) -> Result<String, String> {

	Common::Boundary::Check_Named(EchoRoot, "echo", true)
}

use std::path::Path;
