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

impl<TTask: Prioritized::QueuePrioritized<Kind = Priority::QueuePriorityEnum>>
	QueueStealingQueue<TTask>
{
	/// Submits one task to the injector for its priority.
	///
	/// Thread-safe; callable from any context.
	///
	/// ## Parameters
	///
	/// * `Task` - The task to enqueue. Its `Rank` picks the injector.
	pub fn Submit(&self, Task: TTask) {
		match Task.Rank() {
			Priority::QueuePriorityEnum::High => {
				self.Share.Injector.0.push(Task)
			},

			Priority::QueuePriorityEnum::Normal => {
				self.Share.Injector.1.push(Task)
			},

			Priority::QueuePriorityEnum::Low => {
				self.Share.Injector.2.push(Task)
			},
		}

		self.Share.Wake.notify_one();
	}
}

use super::{
	super::{Prioritized, Priority},
	QueueStealingQueue,
};
