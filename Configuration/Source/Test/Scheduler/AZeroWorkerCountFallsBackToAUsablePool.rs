//! # Echo::Test::Scheduler::AZeroWorkerCountFallsBackToAUsablePool: a zero worker count falls back to a usable pool

#[tokio::test]
async fn Fn() {
	let mut Scheduler = Scheduler::Builder::SchedulerBuilder::Create()
		.WithWorkerCount(0)
		.Build();

	let Ran = Arc::new(AtomicBool::new(false));

	let Marker = Ran.clone();

	Scheduler.Submit(
		async move {
			Marker.store(true, Ordering::SeqCst);
		},
		Task::Priority::TaskPriorityEnum::High,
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
