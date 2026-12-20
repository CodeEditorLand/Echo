//! # Scheduler: the worker pool
//!
//! ## Contract
//!
//! - `Submit<F>(&self, Operation: F, Priority: Task::Priority::Enum)`: wraps
//!   the future in `Task::Struct` and submits it to the pool's queue.
//! - `SubmitTo<F>(&self, Name: &str, Operation: F, Priority:
//!   Task::Priority::Enum)`: like `Submit`, but gates the task on the named
//!   queue's semaphore when that queue carries a `Limit`; an unknown name or
//!   `Unlimited` submits ungated.
//! - `Stop(&mut self)`: signals every worker, waits at most `StopTimeout` (5 s)
//!   per handle, warns about stragglers and abnormal exits and drops any handle
//!   that timed out.
//! - `InWorker() -> bool`: true while the current task runs on an Echo worker
//!   (mechanism: `tokio::task_local!`).
//! - `MUST NOT` propagate a worker join failure or panic during `Stop`; it is
//!   logged and counted.
//!
//! ## Limits
//!
//! - Shutdown drains: `Scheduler::Struct::Stop` sets the flag and workers
//!   finish queued work before exiting, bounded by `StopTimeout` per worker; a
//!   handle that does not stop in time is abandoned with a warning.
//! - `Stop` is idempotent: a second call sees the flag already false and
//!   returns.
//! - Named-queue limits apply to `SubmitTo` tasks; a task waiting for a free
//!   permit occupies its worker until one is released. Untagged `Submit` tasks
//!   are not subject to named-queue limits. A zero limit is rejected by
//!   `Builder::Struct::WithQueue` (and defensively skipped in `Create`).
//! - Each named queue owns its own semaphore: a limit on one queue never gates
//!   another queue, so a saturated `Limit(1)` queue cannot block an unrelated
//!   named queue's permits.
//! - `SubmitTo` keeps the caller's `Priority` on the shared queue, so priority
//!   ordering is global across named queues: a `High` task from one named queue
//!   is drained before `Normal` or `Low` tasks from any other.
//! - Dropping the pool without `Stop` only flips the flag and warns; it does
//!   not await the workers.
//! - `Create` is crate-private; `Builder::Struct::Build` is the only caller.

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
	sync::Semaphore,
	task::JoinHandle,
	time::{Duration, timeout},
};

use crate::{Queue::StealingQueue, Task};

pub mod Builder;

pub mod Concurrency;

pub mod Worker;

tokio::task_local! {
	// Set while a task runs on an Echo worker so `InWorker` can report it. A
	// task that awaits another effect must not submit it to the same bounded
	// pool: every worker may be occupied by a parent awaiting a child.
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

	/// One semaphore per named queue that carries a finite concurrency limit.
	QueueLimits:HashMap<String, Arc<Semaphore>>,
}

impl Struct {

	/// Creates the pool and starts its workers.
	///
	/// Called only by `Builder::Struct::Build`.
	///
	/// ## Parameters
	///
	/// * `WorkerCount` - Number of workers to spawn.
	/// * `Configuration` - Named-queue limits enforced by `SubmitTo`.
	///
	/// # Panics
	///
	/// Panics when called outside a Tokio runtime, because each worker is
	/// started with `tokio::spawn`.
	pub(crate) fn Create(
		WorkerCount:usize,

		Configuration:HashMap<String, Concurrency::Enum>,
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

		let mut QueueLimits = HashMap::new();

		for (Name, Limit) in Configuration {
			match Limit {
				Concurrency::Enum::Limit(0) => {
					warn!(
						"[Scheduler] Named queue '{}' has a zero concurrency \
						 limit; ignoring it.",
						Name
					);
				},

				Concurrency::Enum::Limit(Cap) => {
					QueueLimits.insert(Name, Arc::new(Semaphore::new(Cap)));
				},

				Concurrency::Enum::Unlimited => {},
			}
		}

		Self { IsRunning, Queue, QueueLimits, WorkerHandles }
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

	/// Submits one task to a named queue, honouring that queue's limit.
	///
	/// A queue configured with `Concurrency::Enum::Limit` wraps `Operation` so
	/// the task holds one semaphore permit for its whole run; a queue that is
	/// unknown or configured as `Unlimited` submits without gating.
	///
	/// ## Parameters
	///
	/// * `Name` - The named queue this task belongs to.
	/// * `Operation` - The future to execute.
	/// * `Priority` - The priority for this task.
	pub fn SubmitTo<F>(
		&self,

		Name:&str,

		Operation:F,

		Priority:Task::Priority::Enum,
	) where
		F: Future<Output = ()> + Send + 'static, {
		let Some(Limit) = self.QueueLimits.get(Name).cloned() else {
			self.Submit(Operation, Priority);

			return;
		};

		let QueueName = Name.to_string();

		self.Queue.Submit(Task::Struct::Create(
			async move {
				match Limit.acquire_owned().await {
					Ok(_Permit) => {
						Operation.await;
					},

					Err(Closed) => {
						warn!(
							"[Scheduler] Named queue '{}' semaphore is \
							 closed; dropping task.",
							QueueName
						);
					},
				}
			},

			Priority,
		));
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

		// Wake workers that are idle on `Share.Wake` so they observe the
		// stop flag immediately instead of waiting for the poll timeout.
		self.Queue.Wake();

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

			self.Queue.Wake();
		}
	}
}
