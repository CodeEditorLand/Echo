//! # Scheduler::Worker: one thread of the pool
//!
//! ## Contract
//!
//! - `Create(Context: Context::Struct<Task::Struct>, IsRunning:
//!   Arc<AtomicBool>) -> Self`: binds one worker to its context and the pool's
//!   stop flag.
//! - `Run(self)`: loops over the levels in `High`, `Normal`, `Low` order,
//!   preferring at each level its local deque before stealing from the injector
//!   and peers; when the stop flag is false it drains every queued task and
//!   exits once no task is left; when idle while running, awaits `Share.Wake`
//!   for at most 5 ms.
//! - `MUST` isolate a panicking task: a panic is caught at the poll boundary,
//!   warned about and the worker continues with the next task.
//! - `MUST NOT` busy-spin when the pool is empty: an idle worker waits on
//!   `Wake` with a 5 ms timeout.
//! - `MUST` exit the loop without panicking when `IsRunning` turns false and no
//!   queued work remains.
//!
//! ## Limits
//!
//! - Work is cooperative: a task that never yields blocks its worker.
//! - The steal order is fixed here: `High`, then `Normal`, then `Low`; within a
//!   level the local deque is tried before the injector and peers.
//! - Draining is bounded by `Scheduler::Stop`'s per-worker `StopTimeout`; a
//!   queue that does not empty in time is abandoned with a warning.

use std::{
	future::Future,
	panic::AssertUnwindSafe,
	pin::Pin,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
	task::{Context as PollContext, Poll},
};

use log::{trace, warn};

use tokio::time::{Duration, timeout};

use crate::{Queue::StealingQueue::Context, Task};

/// A task future whose polls are guarded so a panic cannot kill the worker.
struct Guarded {

	/// The future being polled.
	Operation:Task::Operation::Type,
}

impl Future for Guarded {

	/// `Ok(())` when the task completed, or the panic payload it raised.
	type Output = Result<(), Box<dyn std::any::Any + Send>>;

	fn poll(
		mut self: Pin<&mut Self>,

		TaskContext:&mut PollContext<'_>,
	) -> Poll<Self::Output> {
		let This = self.as_mut().get_mut();

		match std::panic::catch_unwind(AssertUnwindSafe(|| {
			This.Operation.as_mut().poll(TaskContext)
		})) {
			Ok(Poll::Ready(())) => Poll::Ready(Ok(())),

			Ok(Poll::Pending) => Poll::Pending,

			Err(Panic) => Poll::Ready(Err(Panic)),
		}
	}
}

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

	/// Runs tasks until the pool's flag says stop and the queue is drained.
	///
	/// Visits each level in `High`, `Normal`, `Low` order and, within a level,
	/// tries the local deque before stealing from the injector and peers. A
	/// panicking task is logged and does not terminate the worker. When the
	/// flag is false and no task is left anywhere, exits. While running and
	/// idle, waits up to 5 ms on `Share.Wake` before checking again.
	pub async fn Run(self) {
		trace!("[Worker {}] Starting run loop.", self.Context.Identifier);

		loop {
			let Running = self.IsRunning.load(Ordering::Relaxed);

			match self.NextTask() {
				Some(Task) => {
					Self::Execute(self.Context.Identifier, Task).await;
				},

				None => {
					// Nothing left anywhere: stop once asked, else wait for a
					// submission or re-poll after 5 ms if the notification
					// was missed.
					if !Running {
						break;
					}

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

	/// Executes one task, catching a panic so the worker stays alive.
	async fn Execute(Identifier:usize, Task:Task::Struct) {
		trace!(
			"[Worker {}] Executing task with priority: {:?}.",

			Identifier, Task.Priority
		);

		if let Err(Panic) =
			crate::Scheduler::RunInside(Guarded { Operation:Task.Operation })
				.await
		{
			let Message = Panic
				.downcast_ref::<&str>()
				.map(|Text| (*Text).to_string())
				.or_else(|| Panic.downcast_ref::<String>().cloned())
				.unwrap_or_else(|| "non-string panic payload".to_string());

			warn!(
				"[Worker {}] Task panicked; worker continues: {}.",

				Identifier, Message
			);
		}
	}

	/// Returns the next task, highest priority level first.
	///
	/// Within each level the local deque is checked before stealing, so a
	/// worker holding a lower-priority local batch cannot delay a higher
	/// priority task sitting in an injector or a peer deque.
	fn NextTask(&self) -> Option<Task::Struct> {
		self.Context
			.Local
			.0
			.pop()
			.or_else(|| {
				self.StealLevel(
					&self.Context.Share.Injector.0,

					&self.Context.Share.Stealer.0,

					&self.Context.Local.0,
				)
			})
			.or_else(|| self.Context.Local.1.pop())
			.or_else(|| {
				self.StealLevel(
					&self.Context.Share.Injector.1,

					&self.Context.Share.Stealer.1,

					&self.Context.Local.1,
				)
			})
			.or_else(|| self.Context.Local.2.pop())
			.or_else(|| {
				self.StealLevel(
					&self.Context.Share.Injector.2,

					&self.Context.Share.Stealer.2,

					&self.Context.Local.2,
				)
			})
	}

	/// Steals one task for one priority level.
	fn StealLevel(
		&self,

		Injector:&crossbeam_deque::Injector<Task::Struct>,

		Stealers:&[crossbeam_deque::Stealer<Task::Struct>],

		Local:&crossbeam_deque::Worker<Task::Struct>,
	) -> Option<Task::Struct> {
		self.Context.Steal(Injector, Stealers, Local)
	}
}
