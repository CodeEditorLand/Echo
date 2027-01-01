//! # Echo::Test::NamedQueues::PriorityOrdersTasksAcrossNamedQueues: priority orders tasks across named queues

#[tokio::test]
async fn Fn() {
	let mut Scheduler = Scheduler::Builder::SchedulerBuilder::Create()
		.WithWorkerCount(1)
		.WithQueue(
			"low",
			Scheduler::Concurrency::SchedulerConcurrency::Limit(1),
		)
		.WithQueue(
			"normal",
			Scheduler::Concurrency::SchedulerConcurrency::Unlimited,
		)
		.WithQueue(
			"high",
			Scheduler::Concurrency::SchedulerConcurrency::Limit(2),
		)
		.Build();

	let Order = Arc::new(Mutex::new(Vec::<u8>::new()));

	// Submitted synchronously before the worker is polled: the shared queue
	// must pick High from "high", then Normal from "normal", then Low from
	// "low", regardless of which named queue each task belongs to.
	for (Label, Queue, Priority) in [
		(1u8, "low", Task::Priority::TaskPriorityEnum::Low),
		(2u8, "normal", Task::Priority::TaskPriorityEnum::Normal),
		(3u8, "high", Task::Priority::TaskPriorityEnum::High),
	] {
		let Order = Order.clone();

		Scheduler.SubmitTo(
			Queue,
			async move {
				Order.lock().expect("order lock").push(Label);
			},
			Priority,
		);
	}

	let Snapshot = Order.clone();

	Wait(|| Snapshot.lock().expect("order lock").len() == 3).await;

	assert_eq!(*Order.lock().expect("order lock"), vec![3, 2, 1]);

	Scheduler.Stop().await;
}

use std::sync::{Arc, Mutex};

use crate::{Queue::Prioritized::QueuePrioritized as _, Scheduler, Task};
use super::super::Support::Wait::Fn as Wait;
