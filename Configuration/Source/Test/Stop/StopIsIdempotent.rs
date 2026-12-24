//! # Echo::Test::Stop::StopIsIdempotent: stop is idempotent

use crate::Queue::Prioritized::Trait as _;

use crate::Scheduler;

#[tokio::test]
async fn Fn() {
	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	Scheduler.Stop().await;

	// The second stop sees the flag already false and returns without waiting.
	Scheduler.Stop().await;
}
