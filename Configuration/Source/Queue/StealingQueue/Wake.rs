//! # Queue::StealingQueue::Wake: wake idle workers
//!
//! ## Contract
//!
//! - `Fn(&self)`: wakes every idle worker and leaves one permit for a late
//!   waiter.
//!
//! ## Limits
//!
//! - Used by pool shutdown so sleeping workers observe the stop flag without
//!   waiting for the idle poll timeout.

impl<TTask: Prioritized::QueuePrioritized<Kind = Priority::QueuePriorityEnum>>
	QueueStealingQueue<TTask>
{
	/// Wakes every idle worker and leaves one permit for a late waiter.
	///
	/// Used by pool shutdown so sleeping workers observe the stop flag
	/// without waiting for the idle poll timeout.
	pub(crate) fn Wake(&self) {
		self.Share.Wake.notify_waiters();

		self.Share.Wake.notify_one();
	}
}

use super::{
	super::{Prioritized, Priority},
	QueueStealingQueue,
};
