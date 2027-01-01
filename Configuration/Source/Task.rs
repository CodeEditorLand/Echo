//! # Task: one schedulable unit and its priority
//!
//! ## Contract
//!
//! - `Struct { Operation, Priority }`: a boxed future and the priority that
//!   picks its deque.
//! - `Create::Fn<F>(Operation: F, Priority: Priority::TaskPriorityEnum) ->
//!   Self` where `F: Future<Output = ()> + Send + 'static`: boxes and pins the
//!   future.
//! - `ImplPrioritized`: `Rank(&self) -> Queue::Priority::TaskPriorityEnum`
//!   translates the task's priority into the queue's enum (mechanism: `match`).
//! - `MUST NOT` accept a non-`Send` or borrowing future (mechanism: trait
//!   bounds on `Create::Fn`).
//!
//! ## Limits
//!
//! - A task reports nothing: its output is `()`.

/// A single schedulable unit of work.
pub struct EchoTaskRow {
	/// The operation a worker will await.
	pub Operation: Operation::TaskOperationType,

	/// The priority that decides the deque this task enters.
	pub Priority: Priority::TaskPriorityEnum,
}

pub mod Create;

pub mod ImplPrioritized;

pub mod Operation;

pub mod Priority;

use crate::Queue::Prioritized;
