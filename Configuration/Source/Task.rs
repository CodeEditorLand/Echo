//! # Task: one schedulable unit and its priority
//!
//! ## What this is
//!
//! A boxed asynchronous operation and the priority that decides which deque
//! it enters. It is the only type the scheduler accepts.
//!
//! ## Why it exists
//!
//! The queue is generic and the pool is not, so one concrete type must join
//! them. Holding the operation and its rank together means a task cannot be
//! submitted to a deque its priority does not name.
//!
//! ## What it refuses
//!
//! - A non-send future: `Send` is the bound, so a task can cross workers.
//! - A borrow: the future is `'static`, so no task outlives its caller.
//! - A second priority: `Rank` translates the one enum into the queue's.
//!
//! Exports: `Struct`, the unit of work; its relations are the child modules.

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

/// Places the task in the deque its priority names.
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
