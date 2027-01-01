//! # Echo::Boundary::Constants::Forbidden_Tokens: research/driver artifacts the product plane must never reference
//!
//! ## Contract
//!
//! - `Const:[&str; 8]`: a view of `Common::Boundary::FORBIDDEN_TOKENS`.
//!
//! ## Limits
//!
//! - View only; Common owns the list.

/// Research/driver artifacts the product plane must never reference.
pub const Const: [&str; 8] = Common::Boundary::FORBIDDEN_TOKENS;
