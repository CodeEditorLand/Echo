//! # Task::ImplPrioritized: expose the task priority as its rank
//!
//! ## Contract
//!
//! - `impl Prioritized::QueuePrioritized for Struct`: `Rank(&self) ->
//!   Queue::Priority::TaskPriorityEnum` translates the task's priority into the
//!   queue's enum (mechanism: `match`).
//!
//! ## Limits
//!
//! - A one-to-one mapping of the three priority levels.

/// Exposes the task's priority to the queue as its rank.
impl Prioritized::QueuePrioritized for EchoTaskRow {
	/// The kind of priority the queue system uses.
	type Kind = crate::Queue::Priority::QueuePriorityEnum;

	/// Translates this task's priority into the queue's enum.
	fn Rank(&self) -> Self::Kind {
		match self.Priority {
			Priority::TaskPriorityEnum::High => {
				crate::Queue::Priority::QueuePriorityEnum::High
			},

			Priority::TaskPriorityEnum::Normal => {
				crate::Queue::Priority::QueuePriorityEnum::Normal
			},

			Priority::TaskPriorityEnum::Low => {
				crate::Queue::Priority::QueuePriorityEnum::Low
			},
		}
	}
}

use crate::Queue::Prioritized;
use super::{EchoTaskRow, Priority};
