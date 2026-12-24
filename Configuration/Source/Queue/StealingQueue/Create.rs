//! # Queue::StealingQueue::Create: build the whole queue system
//!
//! ## Contract
//!
//! - `Fn(Count) -> (Struct<TTask>, Vec<Context::Struct<TTask>>)`: builds one
//!   injector and one set of stealers per priority level and one `Context` per
//!   worker, in index order.
//!
//! ## Limits
//!
//! - The shared half is behind one `Arc`.

use std::sync::Arc;

use crossbeam_deque::{Injector, Stealer, Worker};

use super::super::{Prioritized, Priority};

use super::Context;

use super::Share;

use super::Struct;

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
}
