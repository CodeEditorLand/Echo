//! # Echo::Boundary::Constants: the shared forbidden tables
//!
//! ## Contract
//!
//! - Declares `Forbidden_Tokens` and `Forbidden_Deps`, each a `Const` view of
//!   `Common::Boundary::FORBIDDEN_TOKENS` / `FORBIDDEN_DEPS`.
//!
//! ## Limits
//!
//! - Views only; `Common::Boundary` owns the lists.

pub mod Forbidden_Deps;

pub mod Forbidden_Tokens;
