//! # Scheduler: the worker pool
//!
//! ## Contract
//!
//! - `Struct::Submit<F>(&self, Operation: F, Priority:
//!   Task::Priority::TaskPriorityEnum)`: wraps the future in
//!   `Task::EchoTaskRow` and submits it to the pool's queue.
//! - `Struct::SubmitTo<F>(&self, Name: &str, Operation: F, Priority:
//!   Task::Priority::TaskPriorityEnum)`: like `Submit`, but gates the task on
//!   the named queue's semaphore when that queue carries a `Limit`; an unknown
//!   name or `Unlimited` submits ungated.
//! - `Struct::Stop(&mut self)`: signals every worker, waits at most
//!   `StopTimeout::Const` (5 s) per handle, warns about stragglers and abnormal
//!   exits and drops any handle that timed out.
//! - `InWorker::Fn() -> bool`: true while the current task runs on an Echo
//!   worker (mechanism: `tokio::task_local!`).
//! - `RunInside::Fn(Future)`: runs a future with the worker marker set.
//! - `MUST NOT` propagate a worker join failure or panic during `Stop`; it is
//!   logged and counted.
//!
//! ## Limits
//!
//! - Shutdown drains: `Scheduler::EchoScheduler::Stop` sets the flag and
//!   workers finish queued work before exiting, bounded by `StopTimeout::Const`
//!   per worker; a handle that does not stop in time is abandoned with a
//!   warning.
//! - `Stop` is idempotent: a second call sees the flag already false and
//!   returns.
//! - Named-queue limits apply to `SubmitTo` tasks; a task waiting for a free
//!   permit occupies its worker until one is released. Untagged `Submit` tasks
//!   are not subject to named-queue limits. A zero limit is rejected by
//!   `Builder::SchedulerBuilder::WithQueue` (and defensively skipped in
//!   `Create`).
//! - Each named queue owns its own semaphore: a limit on one queue never gates
//!   another queue, so a saturated `Limit(1)` queue cannot block an unrelated
//!   named queue's permits.
//! - `SubmitTo` keeps the caller's `Priority` on the shared queue, so priority
//!   ordering is global across named queues: a `High` task from one named queue
//!   is drained before `Normal` or `Low` tasks from any other.
//! - Dropping the pool without `Stop` only flips the flag and warns; it does
//!   not await the workers.
//! - `Create` is crate-private; `Builder::SchedulerBuilder::Build` is the only
//!   caller.

tokio::task_local! {
	// Set while a task runs on an Echo worker so `InWorker` can report it. A
	// task that awaits another effect must not submit it to the same bounded
	// pool: every worker may be occupied by a parent awaiting a child.
	static InsideWorker:();
}

/// A pool of workers over one work-stealing queue.
pub struct EchoScheduler {
	/// The queue every submission goes through.
	Queue: StealingQueue::QueueStealingQueue<Task::EchoTaskRow>,

	/// One handle per worker, drained by `Stop`.
	WorkerHandles: Vec<JoinHandle<()>>,

	/// The flag every worker reads to learn it should stop.
	IsRunning: Arc<AtomicBool>,

	/// One semaphore per named queue that carries a finite concurrency limit.
	QueueLimits: BBTreeMap<String, Arc<Semaphore>>,
}

pub mod Builder;

pub mod Concurrency;

pub mod Drop;

pub mod InWorker;

pub mod Methods;

pub mod RunInside;

pub mod StopTimeout;

pub mod Worker;

use std::sync::{Arc, atomic::AtomicBool};

use bbtree::unsync::BBTreeMap;
use tokio::{sync::Semaphore, task::JoinHandle};

use crate::{Queue::StealingQueue, Task};
