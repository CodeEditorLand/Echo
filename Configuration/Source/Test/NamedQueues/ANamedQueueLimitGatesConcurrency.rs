//! # Echo::Test::NamedQueues::ANamedQueueLimitGatesConcurrency: a named queue limit gates concurrency

#[tokio::test]
async fn Fn() {
	let mut Scheduler = Scheduler::Builder::SchedulerBuilder::Create()
		.WithWorkerCount(2)
		.WithQueue(
			"limited",
			Scheduler::Concurrency::SchedulerConcurrency::Limit(1),
		)
		// A later zero limit must be refused without clobbering Limit(1).
		.WithQueue(
			"limited",
			Scheduler::Concurrency::SchedulerConcurrency::Limit(0),
		)
		.Build();

	let Active = Arc::new(AtomicUsize::new(0));

	let Peak = Arc::new(AtomicUsize::new(0));

	let Done = Arc::new(AtomicUsize::new(0));

	for _ in 0..2 {
		let Active = Active.clone();

		let Peak = Peak.clone();

		let Done = Done.clone();

		Scheduler.SubmitTo(
			"limited",
			async move {
				Peak.fetch_max(
					Active.fetch_add(1, Ordering::SeqCst) + 1,
					Ordering::SeqCst,
				);

				tokio::time::sleep(std::time::Duration::from_millis(25)).await;

				Active.fetch_sub(1, Ordering::SeqCst);

				Done.fetch_add(1, Ordering::SeqCst);
			},
			Task::Priority::TaskPriorityEnum::Normal,
		);
	}

	Wait(|| Done.load(Ordering::SeqCst) == 2).await;

	assert_eq!(Peak.load(Ordering::SeqCst), 1);

	Scheduler.Stop().await;
}

use std::sync::{
	Arc,
	atomic::{AtomicUsize, Ordering},
};

use crate::{Queue::Prioritized::QueuePrioritized as _, Scheduler, Task};
use super::super::Support::Wait::Fn as Wait;
