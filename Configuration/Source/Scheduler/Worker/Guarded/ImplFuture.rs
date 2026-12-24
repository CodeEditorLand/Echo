//! # Scheduler::Worker::Guarded::ImplFuture: guarded polling
//!
//! ## Contract
//!
//! - `impl Future for Struct`: polls the operation inside `catch_unwind`,
//!   returning the panic payload as `Err`.
//!
//! ## Limits
//!
//! - Catches a panic at the poll boundary only.

use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::pin::Pin;
use std::task::{Context as PollContext, Poll};

use super::Struct;

impl Future for Struct {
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
