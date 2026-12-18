//! # Scheduler::Worker: one thread of the pool
//!
//! ## What this is
//!
//! The loop that runs on one thread: take a local task, else steal one, else
//! yield briefly, until the pool's flag says stop.
//!
//! ## Why it exists
//!
//! The pool must not care which worker runs which task, so each worker owns
//! its context and finds its own work. Keeping the loop here means the pool
//! only starts and stops workers; it never schedules.
//!
//! ## What it refuses
//!
//! - A busy spin: an empty pool sleeps one millisecond before retrying.
//! - A panic on shutdown: the loop reads the flag and returns.
//! - A second steal order: `High`, then `Normal`, then `Low`, in one place.
//!
//! Exports: `Struct`, one worker's loop.

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

use log::trace;
use tokio::time::{Duration, timeout};

use crate::{Queue::StealingQueue::Context, Task};

/// One worker thread's loop over the queue.
pub struct Struct {
	/// This worker's own deques and its view of the shared half.
	Context:Context::Struct<Task::Struct>,

	/// The flag shared with the pool; `false` means stop.
	IsRunning:Arc<AtomicBool>,
}

impl Struct {
	/// Creates a worker from its context and the pool's flag.
	///
	/// ## Parameters
	///
	/// * `Context` - This worker's deques and shared reference.
	/// * `IsRunning` - The flag that ends the loop.
	///
	/// ## Returns
	///
	/// A worker ready for `Run`.
	pub fn Create(
		Context:Context::Struct<Task::Struct>,

		IsRunning:Arc<AtomicBool>,
	) -> Self {
		Self { Context, IsRunning }
	}

	/// Runs tasks until the pool's flag says stop.
	///
	/// Prefers the local deques, then steals, then sleeps briefly. The loop
	/// exits when `IsRunning` turns false, which `Stop` or a drop does.
	pub async fn Run(self) {
		trace!("[Worker {}] Starting run loop.", self.Context.Identifier);

		while self.IsRunning.load(Ordering::Relaxed) {
			// First, take from this worker's own deques.
			let TaskOption = self.PopLocal();

			match TaskOption {
				Some(Task) => {
					trace!(
						"[Worker {}] Executing local task with priority: 						 {:?}.",

						self.Context.Identifier, Task.Priority
					);

					crate::Scheduler::RunInside(Task.Operation).await;

					continue;
				},

				None => {},
			}

			// Then try to steal from the rest of the pool.
			let TaskOption = self.StealFromSystem();

			match TaskOption {
				Some(Task) => {
					trace!(
						"[Worker {}] Executing stolen task with priority: 						 {:?}.",

						self.Context.Identifier, Task.Priority
					);

					crate::Scheduler::RunInside(Task.Operation).await;
				},

				None => {
					// No work anywhere: wait for a submission (or poll again
					// shortly). Polling every millisecond woke every idle
					// worker 1000 times a second and added up to a
					// millisecond of latency to the next task.
					let _ = timeout(
						Duration::from_millis(5),
						self.Context.Share.Wake.notified(),
					)
					.await;
				},
			}
		}

		trace!("[Worker {}] Run loop finished.", self.Context.Identifier);
	}

	/// Pops one task from the local deques, highest priority first.
	///
	/// ## Returns
	///
	/// The highest-priority local task, or `None` when all are empty.
	fn PopLocal(&self) -> Option<Task::Struct> {
		self.Context
			.Local
			.0
			.pop()
			.or_else(|| self.Context.Local.1.pop())
			.or_else(|| self.Context.Local.2.pop())
	}

	/// Steals a batch from the highest level that has work.
	///
	/// ## Returns
	///
	/// A stolen task, or `None` when no level has work.
	fn StealFromSystem(&self) -> Option<Task::Struct> {
		self.Context
			.Steal(
				&self.Context.Share.Injector.0,
				&self.Context.Share.Stealer.0,
				&self.Context.Local.0,
			)
			.or_else(|| {
				self.Context.Steal(
					&self.Context.Share.Injector.1,
					&self.Context.Share.Stealer.1,
					&self.Context.Local.1,
				)
			})
			.or_else(|| {
				self.Context.Steal(
					&self.Context.Share.Injector.2,
					&self.Context.Share.Stealer.2,
					&self.Context.Local.2,
				)
			})
	}
}
