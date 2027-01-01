//! # Task::Priority: when a task runs
//!
//! ## Contract
//!
//! - `Enum { High, Normal, Low }`: the closed, ordered set of task priorities
//!   (`PartialOrd`/`Ord`).
//! - `MUST NOT` admit a free-form level: the set is closed (mechanism: type).
//!
//! ## Limits
//!
//! - Carries no default: a task states its priority at construction.
//! - Never rendered as text by the queue.

/// The execution priority of a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TaskPriorityEnum {

	/// Highest priority; drained before `Normal` and `Low`.
	High,

	/// Standard priority; neither time-critical nor background work.
	Normal,

	/// Background work; deferred while higher work is available.
	Low,
}
