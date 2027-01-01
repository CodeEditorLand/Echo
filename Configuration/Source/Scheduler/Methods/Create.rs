//! # Scheduler::Methods::Create: build the pool and start its workers
//!
//! ## Contract
//!
//! - `Fn(WorkerCount, Configuration) -> Struct`: creates the pool and starts
//!   its workers; one semaphore per named queue with a finite limit.
//!
//! ## Limits
//!
//! - Panics when called outside a Tokio runtime, because each worker is started
//!   with `Hosted::Execution::Spawn::Owned`.

impl super::super::EchoScheduler {
	/// Creates the pool and starts its workers.
	///
	/// Called only by `Builder::SchedulerBuilder::Build`.
	///
	/// ## Parameters
	///
	/// * `WorkerCount` - Number of workers to spawn.
	/// * `Configuration` - Named-queue limits enforced by `SubmitTo`.
	///
	/// # Panics
	///
	/// Panics when called outside a Tokio runtime, because each worker is
	/// started with `Hosted::Execution::Spawn::Owned`.
	pub(crate) fn Create(
		WorkerCount: usize,

		Configuration: BBTreeMap<String, Concurrency::SchedulerConcurrency>,
	) -> Self {
		info!("[Scheduler] Creating scheduler with {} workers.", WorkerCount);

		let IsRunning = Arc::new(AtomicBool::new(true));

		let (Queue, Contexts) = StealingQueue::QueueStealingQueue::<
			Task::EchoTaskRow,
		>::Create(WorkerCount);

		let mut WorkerHandles = Vec::with_capacity(WorkerCount);

		// One task per worker; each consumes its own context.
		for Context in Contexts.into_iter() {
			let IsRunning = IsRunning.clone();

			WorkerHandles.push(
				Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						Worker::SchedulerWorker::Create(Context, IsRunning)
							.Run()
							.await;
					},
				)
				.expect("Scheduler worker requires a Tokio runtime"),
			);
		}

		let mut QueueLimits = BBTreeMap::new();

		for (Name, Limit) in Configuration {
			match Limit {
				Concurrency::SchedulerConcurrency::Limit(0) => {
					warn!(
						"[Scheduler] Named queue '{}' has a zero concurrency \
						 limit; ignoring it.",
						Name
					);
				},

				Concurrency::SchedulerConcurrency::Limit(Cap) => {
					QueueLimits.insert(Name, Arc::new(Semaphore::new(Cap)));
				},

				Concurrency::SchedulerConcurrency::Unlimited => {},
			}
		}

		Self { IsRunning, Queue, QueueLimits, WorkerHandles }
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

use bbtree::unsync::BBTreeMap;
use log::{info, warn};
use tokio::sync::Semaphore;

use super::super::{Concurrency, Worker};
use crate::{Queue::StealingQueue, Task};
