//! # Echo::Test::NamedQueues::NamedQueueLimitsAreIndependent: named queue limits are independent

#[tokio::test]
async fn Fn() {
	let mut Scheduler = Scheduler::Builder::SchedulerBuilder::Create()
		.WithWorkerCount(4)
		.WithQueue(
			"one",
			Scheduler::Concurrency::SchedulerConcurrency::Limit(1),
		)
		.WithQueue(
			"two",
			Scheduler::Concurrency::SchedulerConcurrency::Limit(2),
		)
		.Build();

	let OneActive = Arc::new(AtomicUsize::new(0));

	let OnePeak = Arc::new(AtomicUsize::new(0));

	let TwoActive = Arc::new(AtomicUsize::new(0));

	let TwoPeak = Arc::new(AtomicUsize::new(0));

	let Done = Arc::new(AtomicUsize::new(0));

	// Both queues are submitted before any worker runs: "one" may run only
	// one task at a time, while "two" must still reach its own cap of two.
	let Queues = vec![
		("one", OneActive.clone(), OnePeak.clone()),
		("two", TwoActive.clone(), TwoPeak.clone()),
	];

	for (Queue, Active, Peak) in Queues {
		for _ in 0..2 {
			let Active = Active.clone();

			let Peak = Peak.clone();

			let Done = Done.clone();

			Scheduler.SubmitTo(
				Queue,
				async move {
					Peak.fetch_max(
						Active.fetch_add(1, Ordering::SeqCst) + 1,
						Ordering::SeqCst,
					);

					tokio::time::sleep(std::time::Duration::from_millis(50))
						.await;

					Active.fetch_sub(1, Ordering::SeqCst);

					Done.fetch_add(1, Ordering::SeqCst);
				},
				Task::Priority::TaskPriorityEnum::Normal,
			);
		}
	}

	Wait(|| Done.load(Ordering::SeqCst) == 4).await;

	assert_eq!(OnePeak.load(Ordering::SeqCst), 1);

	assert_eq!(TwoPeak.load(Ordering::SeqCst), 2);

	Scheduler.Stop().await;
}

use std::sync::{
	Arc,
	atomic::{AtomicUsize, Ordering},
};

use crate::{Queue::Prioritized::QueuePrioritized as _, Scheduler, Task};
use super::super::Support::Wait::Fn as Wait;
