//! # Echo::Test::Scheduler::InWorkerIsTrueInsideATaskAndFalseOutside: in-worker is true inside a task and false outside

#[tokio::test]
async fn Fn() {
	assert!(!Scheduler::InWorker::Fn());

	let mut Scheduler = Scheduler::Builder::SchedulerBuilder::Create()
		.WithWorkerCount(1)
		.Build();

	let Seen = Arc::new(Mutex::new(None::<bool>));

	let Marker = Seen.clone();

	Scheduler.Submit(
		async move {
			*Marker.lock().expect("seen lock") =
				Some(Scheduler::InWorker::Fn());
		},
		Task::Priority::TaskPriorityEnum::Normal,
	);

	Wait(|| Seen.lock().expect("seen lock").is_some()).await;

	assert_eq!(*Seen.lock().expect("seen lock"), Some(true));

	assert!(!Scheduler::InWorker::Fn());

	Scheduler.Stop().await;
}

use std::sync::{Arc, Mutex};

use crate::{Queue::Prioritized::QueuePrioritized as _, Scheduler, Task};
use super::super::Support::Wait::Fn as Wait;
