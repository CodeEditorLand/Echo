//! # Echo::Test::Scheduler::AZeroWorkerCountFallsBackToAUsablePool: a zero worker count falls back to a usable pool

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::Queue::Prioritized::Trait as _;

use crate::Scheduler;

use crate::Task;

use super::super::Support::Wait::Fn as Wait;

#[tokio::test]
async fn Fn() {
	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(0).Build();

	let Ran = Arc::new(AtomicBool::new(false));

	let Marker = Ran.clone();

	Scheduler.Submit(
		async move {
			Marker.store(true, Ordering::SeqCst);
		},
		Task::Priority::Enum::High,
	);

	Wait(|| Ran.load(Ordering::SeqCst)).await;

	Scheduler.Stop().await;
}
