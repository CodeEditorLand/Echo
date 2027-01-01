//! # Echo::Test::NamedQueues::AZeroQueueLimitIsRefusedAndTheTaskStillRuns: a zero queue limit is refused and the task still runs

#[tokio::test]
async fn Fn() {
	let mut Scheduler = Scheduler::Builder::SchedulerBuilder::Create()
		.WithWorkerCount(1)
		.WithQueue(
			"zero",
			Scheduler::Concurrency::SchedulerConcurrency::Limit(0),
		)
		.Build();

	let Ran = Arc::new(AtomicBool::new(false));

	let Marker = Ran.clone();

	Scheduler.SubmitTo(
		"zero",
		async move {
			Marker.store(true, Ordering::SeqCst);
		},
		Task::Priority::TaskPriorityEnum::Normal,
	);

	Wait(|| Ran.load(Ordering::SeqCst)).await;

	Scheduler.Stop().await;
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

use crate::{Queue::Prioritized::QueuePrioritized as _, Scheduler, Task};
use super::super::Support::Wait::Fn as Wait;
