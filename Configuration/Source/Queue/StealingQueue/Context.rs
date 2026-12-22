//! # Queue::StealingQueue::Context: one worker's half of the queue
//!
//! ## Contract
//!
//! - `Struct { Identifier, Local, Share }`: one worker's index, its three local
//!   deques in `High`, `Normal`, `Low` order and a reference to the shared
//!   half.
//! - `Steal(Injector, Stealers, Local) -> Option<TTask>`: tries the injector,
//!   then peers from a random start, skipping the worker's own index.
//! - `MUST NOT` steal from self: `Identifier` is compared before a peer is
//!   asked (mechanism: `if` on the index).
//!
//! ## Limits
//!
//! - With one worker (`Stealers.len() <= 1`) there is no peer to steal from and
//!   `Steal` returns `None` after the injector.
//! - `crossbeam_deque::Worker` is not shareable: the deques are owned and the
//!   context is moved, never cloned.

use std::sync::Arc;

use crossbeam_deque::{Injector, Steal, Stealer, Worker};

use rand::RngExt;

use super::Share;

/// Everything one worker thread needs to run.
pub struct Struct<TTask> {

	/// The worker's index, used to avoid stealing from itself.
	pub Identifier:usize,

	/// The worker's own deques, in `High`, `Normal`, `Low` order.
	pub Local:(Worker<TTask>, Worker<TTask>, Worker<TTask>),

	/// The components shared by every worker.
	pub Share:Arc<Share::Struct<TTask>>,
}

impl<TTask> Struct<TTask> {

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

		Injector:&'a Injector<TTask>,

		Stealers:&'a [Stealer<TTask>],

		Local:&'a Worker<TTask>,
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
