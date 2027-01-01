//! # Scheduler::RunInside: run a future with the worker marker
//!
//! ## Contract
//!
//! - `Fn<F: Future>(Future) -> F::Output`: runs `Future` with the worker marker
//!   set.
//!
//! ## Limits
//!
//! - Marks the task-local only; it does not submit work.

/// Run `Future` with the worker marker set.
pub(crate) async fn Fn<F: Future>(Future: F) -> F::Output {
	super::InsideWorker.scope((), Future).await
}

use std::future::Future;
