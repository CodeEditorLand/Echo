//! # Echo::Test::Stop::StopIsIdempotent: stop is idempotent

#[tokio::test]
async fn Fn() {
	let mut Scheduler = Scheduler::Builder::SchedulerBuilder::Create()
		.WithWorkerCount(1)
		.Build();

	Scheduler.Stop().await;

	// The second stop sees the flag already false and returns without waiting.
	Scheduler.Stop().await;
}

use crate::{Queue::Prioritized::QueuePrioritized as _, Scheduler};
