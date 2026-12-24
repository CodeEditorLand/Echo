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

use super::super::{Prioritized, Priority};

use super::Struct;

impl<TTask:Prioritized::Trait<Kind = Priority::Enum>> Struct<TTask> {
	/// Wakes every idle worker and leaves one permit for a late waiter.
	///
	/// Used by pool shutdown so sleeping workers observe the stop flag
	/// without waiting for the idle poll timeout.
	pub(crate) fn Wake(&self) {
		self.Share.Wake.notify_waiters();

		self.Share.Wake.notify_one();
	}
}
