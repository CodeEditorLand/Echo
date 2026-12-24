//! # Queue::StealingQueue::Submit: enqueue one task
//!
//! ## Contract
//!
//! - `Fn(&self, Task)`: pushes `Task` to the injector its `Rank` names and
//!   notifies one idle worker.
//!
//! ## Limits
//!
//! - Thread-safe; callable from any context.

use super::super::{Prioritized, Priority};

use super::Struct;

impl<TTask:Prioritized::Trait<Kind = Priority::Enum>> Struct<TTask> {
	/// Submits one task to the injector for its priority.
	///
	/// Thread-safe; callable from any context.
	///
	/// ## Parameters
	///
	/// * `Task` - The task to enqueue. Its `Rank` picks the injector.
	pub fn Submit(&self, Task:TTask) {
		match Task.Rank() {
			Priority::Enum::High => self.Share.Injector.0.push(Task),

			Priority::Enum::Normal => self.Share.Injector.1.push(Task),

			Priority::Enum::Low => self.Share.Injector.2.push(Task),
		}

		self.Share.Wake.notify_one();
	}
}
