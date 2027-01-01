//! # Queue::StealingQueue::Share: the half every thread reads
//!
//! ## Contract
//!
//! - `Struct { Injector, Stealer, Wake }`: one injector and one stealer list
//!   per priority level, plus the `Notify` that wakes an idle worker.
//! - `MUST` keep the three tuples positional in `High`, `Normal`, `Low` order.
//!
//! ## Limits
//!
//! - Holds no local deque: the worker-owned deques live in
//!   `Context::StealingQueueContextRow`.

/// The components of the queue that every thread may read.
pub struct StealingQueueShare<TTask> {
	/// One global multi-producer queue per level, in `High`, `Normal`,
	/// `Low` order.
	pub Injector: (Injector<TTask>, Injector<TTask>, Injector<TTask>),

	/// One stealer per worker per level, in the same order.
	pub Stealer:
		(Vec<Stealer<TTask>>, Vec<Stealer<TTask>>, Vec<Stealer<TTask>>),

	/// Wakes one idle worker when a task is submitted, so an idle worker
	/// starts the next task without waiting for the poll timeout.
	pub Wake: Notify,
}

use crossbeam_deque::{Injector, Stealer};
use tokio::sync::Notify;
