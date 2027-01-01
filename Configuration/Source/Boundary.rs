//! # Echo::Boundary: the product-plane boundary gate
//!
//! ## Contract
//!
//! - Delegates every rule to `Common::Boundary`: `Scan::Scan_Text::Fn`,
//!   `Scan::Deps_Of::Fn`, `Scan::Facades_Of::Fn`, `Report::Fn`, `Check::Fn`,
//!   and the `Summary::BoundarySummaryType` type and forbidden tables in
//!   `Constants`.
//! - `Report::Fn(EchoRoot)` scans the Echo tree with the silent-null scan
//!   enabled; `Check::Fn(EchoRoot)` refuses as `echo_boundary refused:
//!   <detail>`.
//! - `MUST NOT` read a source key to decide.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; `//` comments outside string and char literals
//!   are stripped.
//! - Echo has no generated tree; the gate does not read Water ledgers.
//!
//! ## Hierarchy
//!
//! - `Constants`: the forbidden token/dependency tables.
//! - `Summary`: the report type alias.
//! - `Scan`: `Scan_Text`, `Deps_Of`, `Facades_Of`.
//! - `Report`: the tree scan.
//! - `Check`: the hard gate.

pub mod Check;

pub mod Constants;

pub mod Report;

pub mod Scan;

pub mod Summary;
