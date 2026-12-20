//! # Echo::Test::Assembly: Element assembly declaration test
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly_Test!(Echo, "Echo")`: generates the tests
//!   that fold and validate `Echo::Assembly`.
//! - `MUST` fail when `Assembly::Graph` does not fold or `Check` finds a
//!   material without an address (mechanism: macro-generated test assertions).
//!
//! ## Limits
//!
//! - Checks the declaration only; it does not exercise the queue or the
//!   scheduler at runtime.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

Compositional::Element_Assembly_Test!(Echo, "Echo");
