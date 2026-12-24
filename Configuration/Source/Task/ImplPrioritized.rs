//! # Task::ImplPrioritized: expose the task priority as its rank
//!
//! ## Contract
//!
//! - `impl Prioritized::Trait for Struct`: `Rank(&self) -> Queue::Priority::Enum`
//!   translates the task's priority into the queue's enum (mechanism: `match`).
//!
//! ## Limits
//!
//! - A one-to-one mapping of the three priority levels.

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

use crate::Queue::Prioritized;

use super::Priority;

use super::Struct;
