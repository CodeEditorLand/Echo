//! # Queue::StealingQueue::Share: the half every thread reads
//!
//! ## What this is
//!
//! One injector and one set of stealers per priority level, held behind one
//! `Arc` so every worker reads the same queues.
//!
//! ## Why it exists
//!
//! A worker must accept submissions from any thread and steal from any peer,
//! so the injectors and stealers must outlive every worker and be reachable
//! from each of them. One value behind one `Arc` is that lifetime.
//!
//! ## What it refuses
//!
//! - A local deque: the deques that are not safe to share live in `Context`,
//!   never here.
//! - A fourth level: the three tuples are positional and fixed length.
//!
//! Exports: `Struct`, the shared half of the queue.

use crossbeam_deque::{Injector, Stealer};
use tokio::sync::Notify;

/// The components of the queue that every thread may read.
pub struct Struct<TTask> {
	/// One global multi-producer queue per level, in `High`, `Normal`,
	/// `Low` order.
	pub Injector:(Injector<TTask>, Injector<TTask>, Injector<TTask>),

	/// One stealer per worker per level, in the same order.
	pub Stealer:(Vec<Stealer<TTask>>, Vec<Stealer<TTask>>, Vec<Stealer<TTask>>),

	/// Wakes one idle worker when a task is submitted. Without it idle
	/// workers polled every millisecond.
	pub Wake:Notify,
}
