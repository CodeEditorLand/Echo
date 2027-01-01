//! # Scheduler::Methods::Stop: signal and wait for every worker
//!
//! ## Contract
//!
//! - `Fn(&mut self)`: signals every worker, waits at most `StopTimeout::Const`
//!   per handle, warns about stragglers and abnormal exits and drops any handle
//!   that timed out.
//!
//! ## Limits
//!
//! - Idempotent: a second call sees the flag already false and returns.
//! - Never propagates a join failure or panic.

impl super::super::EchoScheduler {

	/// Signals every worker to stop and waits for it to exit.
	///
	/// ## Shutdown bound
	///
	/// Waits at most `StopTimeout::Const` per worker. A worker that does not
	/// stop in time is warned about by pool index, its handle is dropped and
	/// the remaining workers are still awaited. A join failure is warned about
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
			match timeout(StopTimeout::Const, Handle).await {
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
						Index,

						StopTimeout::Const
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
				Stragglers,

				StopTimeout::Const,

				Abnormal
			);
		}
	}
}

use std::sync::atomic::Ordering;

use log::{info, warn};

use tokio::time::timeout;

use super::super::StopTimeout;
