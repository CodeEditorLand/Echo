//! # Echo: the work-stealing task scheduler
//!
//! ## Contract
//!
//! - Declares `Assembly`, `Queue`, `Scheduler` and `Task`, plus the `cfg(test)`
//!   `Test` module.
//! - `MUST` carry the crate-root lint allows for PascalCase identifiers and the
//!   single-match style.
//! - `MUST NOT` route submissions through one central queue: submission goes to
//!   one injector per priority level and each worker owns its own deques.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Scheduler::Struct` owns the pool
//!   and `Queue` owns the work-stealing queue system.
//! - Queued work is not drained on shutdown: `Scheduler::Struct::Stop` signals
//!   the workers and abandons a handle that will not stop.
//!
//! Schema index: the crate root declares its modules.
//!
//! - [`Queue`] - the work-stealing queue system
//! - [`Scheduler`] - the worker pool and its builder
//! - [`Task`] - one schedulable unit and its priority
//!
//! ## Links
//!
//! - [Repository](https://github.com/CodeEditorLand/Echo)
//! - [Architecture](Documentation/GitHub/Architecture.md)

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

pub mod Assembly;

/// The product-plane boundary gate.
pub mod Boundary;

pub mod Queue;

pub mod Scheduler;

pub mod Task;

#[cfg(test)]
mod Test;
