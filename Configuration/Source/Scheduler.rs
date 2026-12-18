//! # Scheduler: the worker pool
//!
//! ## What this is
//!
//! The pool itself: one queue, one handle per worker and one flag that tells
//! every worker to stop. `Submit` is the only way in, `Stop` the only way
//! out.
//!
//! ## Why it exists
//!
//! Callers need to hand CPU-bound work to a pool and forget it. Holding the
//! queue and the handles together means the pool cannot be dropped while a
//! worker still reads its flag, and shutdown has exactly one owner.
//!
//! ## What it refuses
//!
//! - A second pool: `Scheduler::Struct` is the only one; a worker is only its
//!   member.
//! - A drained shutdown: `Stop` signals the workers and abandons a handle that
//!   will not stop; queued work is not run.
//! - An unwrapped join error: a cancelled or panicked worker is warned about,
//!   never propagated.
//!
//! Exports: `Struct`, the pool; its relations are the child modules.

use std::{
	collections::HashMap,
	future::Future,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};

use log::{info, warn};
use tokio::{
	task::JoinHandle,
	time::{Duration, timeout},
};

use crate::{Queue::StealingQueue, Task};

pub mod Builder;

pub mod Concurrency;

pub mod Worker;

tokio::task_local! {
	// Set while a task runs on an Echo worker. A handler that awaits another
	// effect (`RunTime::Run`) must not submit it to the same bounded pool:
	// every worker may be occupied by a parent awaiting a child.
	static InsideWorker:();
}

/// True when the current task is executing on an Echo worker.
pub fn InWorker() -> bool { InsideWorker.try_with(|_| ()).is_ok() }

/// Run `Future` with the worker marker set.
pub(crate) async fn RunInside<F:Future>(Future:F) -> F::Output {
	InsideWorker.scope((), Future).await
}

/// Maximum time `Stop` waits for one worker handle before it warns, drops
/// that handle and continues shutting down. A single stuck worker must not
/// block shutdown.
///
/// Implementation detail: `StopTimeout` is read only by `Stop`.
const StopTimeout:Duration = Duration::from_secs(5);

/// A pool of workers over one work-stealing queue.
pub struct Struct {
	/// The queue every submission goes through.
	Queue:StealingQueue::Struct<Task::Struct>,

	/// One handle per worker, drained by `Stop`.
	WorkerHandles:Vec<JoinHandle<()>>,

	/// The flag every worker reads to learn it should stop.
	IsRunning:Arc<AtomicBool>,
}

impl Struct {
	/// Creates the pool and starts its workers.
	///
	/// Called only by `Builder::Struct::Build`.
	///
	/// ## Parameters
	///
	/// * `WorkerCount` - Number of workers to spawn.
	/// * `_Configuration` - Named-queue limits, reserved for future use.
	pub(crate) fn Create(
		WorkerCount:usize,

		_Configuration:HashMap<String, Concurrency::Enum>,
	) -> Self {
		info!("[Scheduler] Creating scheduler with {} workers.", WorkerCount);

		let IsRunning = Arc::new(AtomicBool::new(true));

		let (Queue, Contexts) =
			StealingQueue::Struct::<Task::Struct>::Create(WorkerCount);

		let mut WorkerHandles = Vec::with_capacity(WorkerCount);

		// One task per worker; each consumes its own context.
		for Context in Contexts.into_iter() {
			let IsRunning = IsRunning.clone();

			let WorkerHandle = tokio::spawn(async move {
				Worker::Struct::Create(Context, IsRunning).Run().await;
			});

			WorkerHandles.push(WorkerHandle);
		}

		Self { Queue, WorkerHandles, IsRunning }
	}

	/// Submits one task to the pool's queue.
	///
	/// The next free worker takes it according to its priority and the steal
	/// order.
	///
	/// ## Parameters
	///
	/// * `Operation` - The future to execute.
	/// * `Priority` - The priority for this task.
	pub fn Submit<F>(&self, Operation:F, Priority:Task::Priority::Enum)
	where
		F: Future<Output = ()> + Send + 'static, {
		self.Queue.Submit(Task::Struct::Create(Operation, Priority));
	}

	/// Signals every worker to stop and waits for it to exit.
	///
	/// ## Shutdown bound
	///
	/// Waits at most `StopTimeout` per worker. A worker that does not stop
	/// in time is warned about by pool index, its handle is dropped and the
	/// remaining workers are still awaited. A join failure is warned about
	/// and never panics or reaches the caller.
	pub async fn Stop(&mut self) {
		if !self.IsRunning.swap(false, Ordering::Relaxed) {
			info!("[Scheduler] Stop already initiated.");

			return;
		}

		info!("[Scheduler] Stopping worker threads...");

		let mut Stragglers = 0usize;

		let mut Abnormal = 0usize;

		for (Index, Handle) in self.WorkerHandles.drain(..).enumerate() {
			match timeout(StopTimeout, Handle).await {
				// Clean exit, including a handle that had already finished.
				Ok(Ok(())) => {},

				// The task was cancelled before its loop could finish.
				Ok(Err(Error)) if Error.is_cancelled() => {
					Abnormal += 1;

					warn!(
						"[Scheduler] Worker {} was cancelled before it \
						 stopped: {}.",
						Index, Error
					);
				},

				// The task panicked; never unwrap or propagate the error.
				Ok(Err(Error)) => {
					Abnormal += 1;

					warn!(
						"[Scheduler] Worker {} ended abnormally while \
						 stopping: {}.",
						Index, Error
					);
				},

				// Still running: warn by index, drop the handle so the wait
				// ends, then continue with the remaining workers.
				Err(_) => {
					Stragglers += 1;

					warn!(
						"[Scheduler] Worker {} did not stop within {:?}; \
						 abandoning its handle and continuing shutdown.",
						Index, StopTimeout
					);
				},
			}
		}

		if Stragglers == 0 && Abnormal == 0 {
			info!("[Scheduler] All workers stopped successfully.");
		} else {
			warn!(
				"[Scheduler] Stop finished with {} worker(s) still running \
				 after the {:?} wait and {} worker(s) ending abnormally.",
				Stragglers, StopTimeout, Abnormal
			);
		}
	}
}

/// Signals the workers when the pool is dropped without `Stop`.
impl Drop for Struct {
	fn drop(&mut self) {
		if self.IsRunning.load(Ordering::Relaxed) {
			warn!(
				"[Scheduler] Dropped without explicit stop. Signaling workers \
				 to terminate."
			);

			self.IsRunning.store(false, Ordering::Relaxed);
		}
	}
}
