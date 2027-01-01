//! # Echo::Test::Stop::StopDrainsQueuedTasksBeforeWorkersExit: stop drains queued tasks before workers exit

#[tokio::test]
async fn Fn() {

	let mut Scheduler =
		Scheduler::Builder::SchedulerBuilder::Create().WithWorkerCount(1).Build();

	let (GateSender, GateReceiver) = tokio::sync::oneshot::channel::<()>();

	let Started = Arc::new(AtomicBool::new(false));

	let StartedMarker = Started.clone();

	Scheduler.Submit(
		async move {
			StartedMarker.store(true, Ordering::SeqCst);

			let _ = GateReceiver.await;
		},

		Task::Priority::TaskPriorityEnum::High,
	);

	Wait(|| Started.load(Ordering::SeqCst)).await;

	let Count = Arc::new(AtomicUsize::new(0));

	for _ in 0..3 {
		let Count = Count.clone();

		Scheduler.Submit(
			async move {
				Count.fetch_add(1, Ordering::SeqCst);
			},

			Task::Priority::TaskPriorityEnum::Low,
		);
	}

	let StopHandle = tokio::spawn(async move {
		Scheduler.Stop().await;
	});

	// Let Stop flip the flag and start waiting, then release the gate.
	tokio::time::sleep(std::time::Duration::from_millis(25)).await;

	GateSender.send(()).expect("gate receiver");

	StopHandle.await.expect("stop task");

	assert_eq!(Count.load(Ordering::SeqCst), 3);
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicUsize, Ordering},
};

use crate::{Queue::Prioritized::QueuePrioritized as _, Scheduler, Task};

use super::super::Support::Wait::Fn as Wait;
