//! # Scheduler::Worker::Create: bind a worker to its context
//!
//! ## Contract
//!
//! - `Fn(Context, IsRunning) -> Struct`: binds one worker to its context and
//!   the pool's stop flag.
//!
//! ## Limits
//!
//! - Does not start the loop; `Run::Fn` does.

use std::sync::{
	Arc,
	atomic::AtomicBool,
};

use crate::{Queue::StealingQueue::Context, Task};

impl super::Struct {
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
}
