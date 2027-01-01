//! # Echo::Test::Scheduler::HighPriorityRunsBeforeNormalAndLow: high priority runs before normal and low

#[tokio::test]
async fn Fn() {

	let mut Scheduler =
		Scheduler::Builder::SchedulerBuilder::Create().WithWorkerCount(1).Build();

	let Order = Arc::new(Mutex::new(Vec::<u8>::new()));

	// Submitted synchronously, before the current-thread runtime polls the
	// worker, so the worker finds all three in its injectors on its first
	// pass and must pick High, then Normal, then Low.
	for (Label, Priority) in [
		(1u8, Task::Priority::TaskPriorityEnum::Low),

		(2u8, Task::Priority::TaskPriorityEnum::Normal),

		(3u8, Task::Priority::TaskPriorityEnum::High),
	] {
		let Order = Order.clone();

		Scheduler.Submit(
			async move {
				Order.lock().expect("order lock").push(Label);
			},

			Priority,
		);
	}

	let Snapshot = Order.clone();

	Wait(|| Snapshot.lock().expect("order lock").len() == 3).await;

	assert_eq!(Order.lock().expect("order lock").clone(), vec![3, 2, 1]);

	Scheduler.Stop().await;
}

use std::sync::{Arc, Mutex};

use crate::{Queue::Prioritized::QueuePrioritized as _, Scheduler, Task};

use super::super::Support::Wait::Fn as Wait;
