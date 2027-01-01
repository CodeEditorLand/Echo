//! # Queue::StealingQueue::Context: one worker's half of the queue
//!
//! ## Contract
//!
//! - `Struct { Identifier, Local, Share }`: one worker's index, its three local
//!   deques in `High`, `Normal`, `Low` order and a reference to the shared
//!   half.
//! - `Steal::Fn(Injector, Stealers, Local) -> Option<TTask>`: tries the
//!   injector, then peers from a random start, skipping the worker's own index.
//! - `MUST NOT` steal from self: `Identifier` is compared before a peer is
//!   asked (mechanism: `if` on the index).
//!
//! ## Limits
//!
//! - With one worker (`Stealers.len() <= 1`) there is no peer to steal from and
//!   `Steal` returns `None` after the injector.
//! - `crossbeam_deque::Worker` is not shareable: the deques are owned and the
//!   context is moved, never cloned.

/// Everything one worker thread needs to run.
pub struct StealingQueueContextRow<TTask> {
	/// The worker's index, used to avoid stealing from itself.
	pub Identifier: usize,

	/// The worker's own deques, in `High`, `Normal`, `Low` order.
	pub Local: (Worker<TTask>, Worker<TTask>, Worker<TTask>),

	/// The components shared by every worker.
	pub Share: Arc<Share::StealingQueueShare<TTask>>,
}

pub mod Steal;

use std::sync::Arc;

use crossbeam_deque::Worker;

use super::Share;
