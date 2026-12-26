//! # Echo::Boundary::Scan::Facades_Of: `pub use` facade lines in product source
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, String)>`: delegates to
//!   `Common::Boundary::Scan::Facades_Of::Fn`.
//!
//! ## Limits
//!
//! - Reads text, not a Rust AST.

/// `pub use` facade lines found in product source, line-numbered.
pub fn Fn(Text:&str) -> Vec<(usize, String)> {

	Common::Boundary::Scan::Facades_Of::Fn(Text)
}
