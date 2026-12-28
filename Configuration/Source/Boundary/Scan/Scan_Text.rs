//! # Echo::Boundary::Scan::Scan_Text: line-numbered forbidden token hits
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, &'static str)>`: delegates to
//!   `Common::Boundary::Scan::Scan_Text::Fn`.
//!
//! ## Limits
//!
//! - `//` comments outside string and char literals are stripped.

/// Line-numbered hits of a forbidden token in code lines.
pub fn Fn(Text:&str) -> Vec<(usize, &'static str)> {

	Common::Boundary::Scan::Scan_Text::Fn(Text)
}
