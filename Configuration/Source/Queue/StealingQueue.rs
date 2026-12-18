//! # Queue::StealingQueue: the queue a caller submits to
//!
//! ## What this is
//!
//! The shared handle over the queue system: three injectors, three sets of
//! stealers, and the two operations a caller needs - build the system and
//! submit one task.
//!
//! ## Why it exists
//!
//! `Create` is the only constructor: it builds every worker's local deque
//! and returns the contexts the workers own, so no worker can start without
//! a deque and no deque can exist without an owner. `Submit` is the only way
//! in.
//!
//! ## What it refuses
//!
//! - A direct push: submission goes through `Rank`, so the caller cannot choose
//!   a deque that disagrees with the task's priority.
//! - A shared local deque: the local deques leave through `Context`, which is
//!   moved into exactly one worker.
//! - A silent loss: every accepted task is in exactly one deque.
//!
//! Exports: `Struct`, the handle; its relations are the child modules.

use std::sync::Arc;

use crossbeam_deque::{Injector, Stealer, Worker};

use super::{Prioritized, Priority};

pub mod Context;

pub mod Share;

/// A generic, priority-aware, work-stealing queue.
pub struct Struct<TTask:Prioritized::Trait<Kind = Priority::Enum>> {
	/// The components every thread shares.
	Share:Arc<Share::Struct<TTask>>,
}

impl<TTask:Prioritized::Trait<Kind = Priority::Enum>> Struct<TTask> {
	/// Builds the whole queue system for `Count` workers.
	///
	/// ## Parameters
	///
	/// * `Count` - Number of workers that will use the system.
	///
	/// ## Returns
	///
	/// The public handle and one `Context` per worker, in index order.
	pub fn Create(Count:usize) -> (Self, Vec<Context::Struct<TTask>>) {
		let mut High:Vec<Worker<TTask>> = Vec::with_capacity(Count);

		let mut Normal:Vec<Worker<TTask>> = Vec::with_capacity(Count);

		let mut Low:Vec<Worker<TTask>> = Vec::with_capacity(Count);

		// For each level, build one local deque per worker and keep the
		// stealer that lets a peer take from it.
		let StealerHigh:Vec<Stealer<TTask>> = (0..Count)
			.map(|_| {
				let Worker = Worker::new_fifo();

				let Stealer = Worker.stealer();

				High.push(Worker);

				Stealer
			})
			.collect();

		let StealerNormal:Vec<Stealer<TTask>> = (0..Count)
			.map(|_| {
				let Worker = Worker::new_fifo();

				let Stealer = Worker.stealer();

				Normal.push(Worker);

				Stealer
			})
			.collect();

		let StealerLow:Vec<Stealer<TTask>> = (0..Count)
			.map(|_| {
				let Worker = Worker::new_fifo();

				let Stealer = Worker.stealer();

				Low.push(Worker);

				Stealer
			})
			.collect();

		// Bundle the shared half behind one `Arc`.
		let Share = Arc::new(Share::Struct {
			Injector:(Injector::new(), Injector::new(), Injector::new()),

			Stealer:(StealerHigh, StealerNormal, StealerLow),

			Wake:tokio::sync::Notify::new(),
		});

		// Give each worker its own deques and a reference to the shared
		// half. The deques are consumed in order rather than removed from
		// the front, so building a pool is linear in the worker count.
		let mut Contexts = Vec::with_capacity(Count);

		let mut High = High.into_iter();

		let mut Normal = Normal.into_iter();

		let mut Low = Low.into_iter();

		for Identifier in 0..Count {
			let (Some(High), Some(Normal), Some(Low)) =
				(High.next(), Normal.next(), Low.next())
			else {
				break;
			};

			Contexts.push(Context::Struct {
				Identifier,

				Local:(High, Normal, Low),

				Share:Share.clone(),
			});
		}

		(Self { Share }, Contexts)
	}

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
