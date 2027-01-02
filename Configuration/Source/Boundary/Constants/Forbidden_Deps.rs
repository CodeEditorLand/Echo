//! # Echo::Boundary::Constants::Forbidden_Deps: research/driver crates a product Element must never depend on
//!
//! ## Contract
//!
//! - `Const: &'static [&str]`: a view of `Common::Boundary::FORBIDDEN_DEPS`.
//!
//! ## Limits
//!
//! - View only; Common owns the list.

/// Research/driver crates a product Element must never depend on.
pub const Const: &'static [&str] = Common::Boundary::FORBIDDEN_DEPS;
