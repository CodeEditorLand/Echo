//! # Task::Priority: when a task runs
//!
//! ## What this is
//!
//! The three levels a task can carry: `High`, `Normal` and `Low`.
//!
//! ## Why it exists
//!
//! The pool must run a UI-blocking task before a background index, and it
//! must do so without inspecting the task. A closed enum is the whole of
//! that decision, so no caller can invent a fourth level or pass a string.
//!
//! ## What it refuses
//!
//! - A free-form level: the set is closed and ordered.
//! - A default: a task states its priority at construction.
//! - A printed spelling: the queue never renders a level as text.
//!
//! Exports: `Enum`, the level of a task.

/// The execution priority of a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Enum {
	/// Directly affects perceived responsiveness; always run first.
	High,

	/// Default priority; not time-critical, not deferrable.
	Normal,

	/// Background work; deferred while higher work is available.
	Low,
}
