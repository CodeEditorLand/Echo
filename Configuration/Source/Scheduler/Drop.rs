//! # Scheduler::Drop: signal workers when the pool is dropped
//!
//! ## Contract
//!
//! - `drop(&mut Struct)`: signals the workers when the pool is dropped without
//!   `Stop`.
//!
//! ## Limits
//!
//! - Does not await the workers.

impl Drop for super::EchoScheduler {

	fn drop(&mut self) {
		if self.IsRunning.load(Ordering::Relaxed) {
			warn!(
				"[Scheduler] Dropped without explicit stop. Signaling workers \
				 to terminate."
			);

			self.IsRunning.store(false, Ordering::Relaxed);

			self.Queue.Wake();
		}
	}
}

use std::sync::atomic::Ordering;

use log::warn;
