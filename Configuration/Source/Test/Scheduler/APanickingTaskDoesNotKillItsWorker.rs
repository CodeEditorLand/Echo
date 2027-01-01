//! # Echo::Test::Scheduler::APanickingTaskDoesNotKillItsWorker: a panicking task does not kill its worker

#[tokio::test]
async fn Fn() {

	let mut Scheduler =
		Scheduler::Builder::SchedulerBuilder::Create().WithWorkerCount(1).Build();

	Scheduler.Submit(
		async {
			panic!("intentional task panic");
		},

		Task::Priority::TaskPriorityEnum::Normal,
	);

	let Ran = Arc::new(AtomicBool::new(false));

	let Marker = Ran.clone();

	Scheduler.Submit(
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
