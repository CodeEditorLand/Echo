//! # Echo::Test::Scheduler::LowPriorityIsNotStarvedAfterAHighPriorityBurst: low priority is not starved after a high priority burst

#[tokio::test]
async fn Fn() {
	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	let HighDone = Arc::new(AtomicUsize::new(0));

	for _ in 0..32 {
		let HighDone = HighDone.clone();

		Scheduler.Submit(
			async move {
				HighDone.fetch_add(1, Ordering::SeqCst);
			},
			Task::Priority::Enum::High,
		);
	}

	let LowRan = Arc::new(AtomicBool::new(false));

	let Marker = LowRan.clone();

	Scheduler.Submit(
		async move {
			Marker.store(true, Ordering::SeqCst);
		},
		Task::Priority::Enum::Low,
	);

	Wait(|| LowRan.load(Ordering::SeqCst)).await;

	assert_eq!(HighDone.load(Ordering::SeqCst), 32);

	Scheduler.Stop().await;
}

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::Queue::Prioritized::Trait as _;

use crate::Scheduler;

use crate::Task;

use super::super::Support::Wait::Fn as Wait;
