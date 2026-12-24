//! # Echo::Test::Scheduler::ASubmittedTaskRuns: a submitted task runs

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::Queue::Prioritized::Trait as _;

use crate::Scheduler;

use crate::Task;

use super::super::Support::Wait::Fn as Wait;

#[tokio::test]
async fn Fn() {
	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	let Ran = Arc::new(AtomicBool::new(false));

	let Marker = Ran.clone();

	Scheduler.Submit(
		async move {
			Marker.store(true, Ordering::SeqCst);
		},
		Task::Priority::Enum::Normal,
	);

	Wait(|| Ran.load(Ordering::SeqCst)).await;

	Scheduler.Stop().await;
}
