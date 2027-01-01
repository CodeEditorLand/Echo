//! # Scheduler::Builder::Build: start the pool
//!
//! ## Contract
//!
//! - `Fn(self) -> Scheduler::EchoScheduler`: emits the `land:echo:scheduler:start`
//!   telemetry event and starts the pool.
//!
//! ## Limits
//!
//! - Panics when called outside a Tokio runtime, because the pool spawns its
//!   workers with `tokio::spawn`.

impl super::SchedulerBuilder {

	/// Builds the pool and starts its workers.
	///
	/// # Panics
	///
	/// Panics when called outside a Tokio runtime, because the pool spawns
	/// its workers with `tokio::spawn`.
	///
	/// ## Returns
	///
	/// A running `Scheduler::EchoScheduler`.
	pub fn Build(self) -> super::super::EchoScheduler {
		// Telemetry: emit one `land:echo:scheduler:start` event per built
		// pool with its worker count; a no-op when telemetry is disabled.
		let WorkerCount = format!("{}", self.Count);

		Common::Telemetry::Capture::Event::Typed(
			Common::Generated::TelemetrySchema::Event::EchoSchedulerStart,

			Some(vec![(
				Common::Generated::TelemetrySchema::Keys::WorkerCount,

				WorkerCount.as_str(),
			)]),
		);

		super::super::EchoScheduler::Create(self.Count, self.Configuration)
	}
}
