//! # Echo::Boundary::Scan: the boundary text and manifest scanners
//!
//! ## Contract
//!
//! - Declares `Scan_Text`, `Deps_Of` and `Facades_Of`, each a `Fn` view of
//!   `Common::Boundary::Scan`.
//!
//! ## Limits
//!
//! - Each leaf delegates; the rules live in `Common::Boundary`.

pub mod Deps_Of;

pub mod Facades_Of;

pub mod Scan_Text;
