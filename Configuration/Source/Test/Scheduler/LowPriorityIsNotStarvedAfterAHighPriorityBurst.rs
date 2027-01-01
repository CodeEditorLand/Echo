//! # Echo::Test::Scheduler::LowPriorityIsNotStarvedAfterAHighPriorityBurst: low priority is not starved after a high priority burst

#[tokio::test]
async fn Fn() {
	let mut Scheduler = Scheduler::Builder::SchedulerBuilder::Create()
		.WithWorkerCount(1)
		.Build();

	let HighDone = Arc::new(AtomicUsize::new(0));

	for _ in 0..32 {
		let HighDone = HighDone.clone();

		Scheduler.Submit(
			async move {
				HighDone.fetch_add(1, Ordering::SeqCst);
			},
			Task::Priority::TaskPriorityEnum::High,
		);
	}

	let LowRan = Arc::new(AtomicBool::new(false));

	let Marker = LowRan.clone();

	Scheduler.Submit(
		async move {
			Marker.store(true, Ordering::SeqCst);
		},
		Task::Priority::TaskPriorityEnum::Low,
	);

	Wait(|| LowRan.load(Ordering::SeqCst)).await;

	assert_eq!(HighDone.load(Ordering::SeqCst), 32);

	Scheduler.Stop().await;
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicUsize, Ordering},
};

use crate::{Queue::Prioritized::QueuePrioritized as _, Scheduler, Task};
use super::super::Support::Wait::Fn as Wait;
