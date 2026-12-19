//! # Scheduler::Worker: one thread of the pool
//!
//! ## Contract
//!
//! - `Create(Context: Context::Struct<Task::Struct>, IsRunning:
//!   Arc<AtomicBool>) -> Self`: binds one worker to its context and the pool's
//!   stop flag.
//! - `Run(self)`: loops while `IsRunning` is true, preferring local deques
//!   (`High`, `Normal`, `Low`), then stealing from the injectors in the same
//!   order, then awaiting `Share.Wake` for at most 5 ms.
//! - `MUST NOT` busy-spin when the pool is empty: an idle worker waits on
//!   `Wake` with a 5 ms timeout.
//! - `MUST` exit the loop without panicking when `IsRunning` turns false.
//!
//! ## Limits
//!
//! - Work is cooperative: a task that never yields blocks its worker.
//! - The steal order is fixed here: `High`, then `Normal`, then `Low`.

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
	/// Prefers the local deques, then steals, then waits up to 5 ms on
	/// `Share.Wake` before checking again. The loop exits when `IsRunning`
	/// turns false, which `Stop` or a drop does.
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
					// No work anywhere: wait for a submission, or re-poll
					// after 5 ms if the notification was missed.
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
