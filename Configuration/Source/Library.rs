//! # Echo: the work-stealing task scheduler
//!
//! ## What this is
//!
//! A priority-aware work-stealing pool for CPU-bound work. Every core stays
//! busy because an idle worker steals from a busy one instead of waiting on
//! a central queue.
//!
//! ## Why it exists
//!
//! `tokio::spawn` is built for I/O: a CPU-bound parse, diff or index blocks
//! the executor every other task shares. Echo gives that work its own pool,
//! its own priority order and its own shutdown, so a UI-blocking task
//! pre-empts background indexing without starving either.
//!
//! ## What it refuses
//!
//! - A central bottleneck: submission goes to one injector per level and each
//!   worker owns its own deques.
//! - A drained shutdown: `Scheduler::Struct::Stop` signals the workers and
//!   abandons a handle that will not stop; queued work is not run.
//! - A second scheduler: `Scheduler::Struct` is the only pool.
//!
//! Schema index: the crate root declares its three modules.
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

pub mod Queue;

pub mod Scheduler;

pub mod Task;

#[cfg(test)]
mod Test;
