//! # Task: one schedulable unit and its priority
//!
//! ## Contract
//!
//! - `Struct { Operation, Priority }`: a boxed future and the priority that
//!   picks its deque.
//! - `Create<F>(Operation: F, Priority: Priority::Enum) -> Self` where `F:
//!   Future<Output = ()> + Send + 'static`: boxes and pins the future.
//! - `Rank(&self) -> Queue::Priority::Enum`: translates the task's priority
//!   into the queue's enum (mechanism: `match`).
//! - `MUST NOT` accept a non-`Send` or borrowing future (mechanism: trait
//!   bounds on `Create`).
//!
//! ## Limits
//!
//! - A task reports nothing: its output is `()`.

use std::{future::Future, pin::Pin};

use crate::Queue::Prioritized;

pub mod Operation;

pub mod Priority;

/// A single schedulable unit of work.
pub struct Struct {

	/// The operation a worker will await.
	pub Operation:Operation::Type,

	/// The priority that decides the deque this task enters.
	pub Priority:Priority::Enum,
}

impl Struct {

	/// Creates a task from a future and a priority.
	///
	/// ## Parameters
	///
	/// * `Operation` - The future to execute.
	/// * `Priority` - The priority for this task.
	pub fn Create<F>(Operation:F, Priority:Priority::Enum) -> Self
	where
		F: Future<Output = ()> + Send + 'static, {
		Self { Operation:Box::pin(Operation), Priority }
	}
}

/// Exposes the task's priority to the queue as its rank.
impl Prioritized::Trait for Struct {

	/// The kind of priority the queue system uses.
	type Kind = crate::Queue::Priority::Enum;

	/// Translates this task's priority into the queue's enum.
	fn Rank(&self) -> Self::Kind {
		match self.Priority {
			Priority::Enum::High => crate::Queue::Priority::Enum::High,

			Priority::Enum::Normal => crate::Queue::Priority::Enum::Normal,

			Priority::Enum::Low => crate::Queue::Priority::Enum::Low,
		}
	}
}
