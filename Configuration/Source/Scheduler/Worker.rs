//! # Scheduler::Worker: one thread of the pool
//!
//! ## Contract
//!
//! - `Create::Fn(Context: Context::StealingQueueContextRow<Task::EchoTaskRow>,
//!   IsRunning: Arc<AtomicBool>) -> Self`: binds one worker to its context and
//!   the pool's stop flag.
//! - `Run::Fn(self)`: loops over the levels in `High`, `Normal`, `Low` order,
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
//! - Draining is bounded by `Scheduler::EchoScheduler::Stop`'s per-worker
//!   `StopTimeout::Const`; a queue that does not empty in time is abandoned
//!   with a warning.

/// One worker thread's loop over the queue.
pub struct SchedulerWorker {
	/// This worker's own deques and its view of the shared half.
	Context: Context::StealingQueueContextRow<Task::EchoTaskRow>,

	/// The flag shared with the pool; `false` means stop.
	IsRunning: Arc<AtomicBool>,
}

pub mod Create;

pub mod Execute;

pub mod Guarded;

pub mod NextTask;

pub mod Run;

pub mod StealLevel;

use std::sync::{Arc, atomic::AtomicBool};

use crate::{Queue::StealingQueue::Context, Task};
