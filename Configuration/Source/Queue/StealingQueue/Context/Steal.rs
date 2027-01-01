//! # Queue::StealingQueue::Context::Steal: steal one task
//!
//! ## Contract
//!
//! - `Fn(&self, Injector, Stealers, Local) -> Option<TTask>`: tries the global
//!   injector first, then walks every peer once from a random start, skipping
//!   this worker's own deque.
//!
//! ## Limits
//!
//! - With one worker there is no peer to steal from.

impl<TTask> StealingQueueContextRow<TTask> {
	/// Attempts to steal one task for a priority level.
	///
	/// Tries the global injector first, then walks every peer once from a
	/// random start (skipping this worker's own deque), so load spreads
	/// without a contention hotspot.
	///
	/// ## Parameters
	///
	/// * `Injector` - The global injector for the target level.
	/// * `Stealers` - The peer stealers for the target level.
	/// * `Local` - This worker's deque for the target level.
	///
	/// ## Returns
	///
	/// A stolen task, or `None` when this level has no work.
	pub fn Steal<'a>(
		&self,

		Injector: &'a Injector<TTask>,

		Stealers: &'a [Stealer<TTask>],

		Local: &'a Worker<TTask>,
	) -> Option<TTask> {
		// Move a batch into the local deque and take one task at once. A
		// contended steal is retried so a transient conflict is not mistaken
		// for an empty level.
		loop {
			match Injector.steal_batch_and_pop(Local) {
				Steal::Success(Task) => return Some(Task),

				Steal::Empty => break,

				Steal::Retry => continue,
			}
		}

		let Count = Stealers.len();

		if Count <= 1 {
			// No peer exists, so there is nobody to steal from.
			return None;
		}

		// Allocation-free random start, then walk every peer once.
		let mut Rng = rand::rng();

		let Start = Rng.random_range(0..Count);

		for Step in 0..Count {
			let Index = (Start + Step) % Count;

			// Never steal from this worker's own deque.
			if Index == self.Identifier {
				continue;
			}

			loop {
				match Stealers[Index].steal_batch_and_pop(Local) {
					Steal::Success(Task) => return Some(Task),

					Steal::Empty => break,

					Steal::Retry => continue,
				}
			}
		}

		None
	}
}

use crossbeam_deque::{Injector, Steal, Stealer, Worker};
use rand::RngExt;

use super::StealingQueueContextRow;
