//! # Echo::Boundary::Constants::Forbidden_Deps: research/driver crates a product Element must never depend on
//!
//! ## Contract
//!
//! - `Const:[&str; 17]`: a view of `Common::Boundary::FORBIDDEN_DEPS`.
//!
//! ## Limits
//!
//! - View only; Common owns the list.

/// Research/driver crates a product Element must never depend on.
pub const Const: [&str; 17] = Common::Boundary::FORBIDDEN_DEPS;
