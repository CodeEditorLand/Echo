//! # Echo::Test::Stop::StopAbandonsAStuckWorkerAfterTheTimeout: stop abandons a stuck worker after the timeout

#[tokio::test]
async fn Fn() {
	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	let Started = Arc::new(AtomicBool::new(false));

	let Marker = Started.clone();

	Scheduler.Submit(
		async move {
			Marker.store(true, Ordering::SeqCst);

			std::future::pending::<()>().await;
		},
		Task::Priority::Enum::Normal,
	);

	Wait(|| Started.load(Ordering::SeqCst)).await;

	let Begin = tokio::time::Instant::now();

	Scheduler.Stop().await;

	let Elapsed = Begin.elapsed();

	assert!(
		Elapsed >= std::time::Duration::from_secs(5),
		"stopped before the worker timeout: {Elapsed:?}"
	);

	let Again = tokio::time::Instant::now();

	Scheduler.Stop().await;

	assert!(Again.elapsed() < std::time::Duration::from_secs(1));
}

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::Queue::Prioritized::Trait as _;

use crate::Scheduler;

use crate::Task;

use super::super::Support::Wait::Fn as Wait;
