//! # Echo::Test::Scheduler::ManyWorkersStealEveryPriorityWithoutLosingTasks: many workers steal every priority without losing tasks

#[tokio::test]
async fn Fn() {
	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(4).Build();

	let Count = Arc::new(AtomicUsize::new(0));

	for Index in 0..80usize {
		let Count = Count.clone();

		let Priority = match Index % 3 {
			0 => Task::Priority::Enum::High,

			1 => Task::Priority::Enum::Normal,

			_ => Task::Priority::Enum::Low,
		};

		Scheduler.Submit(
			async move {
				Count.fetch_add(1, Ordering::SeqCst);
			},
			Priority,
		);
	}

	Wait(|| Count.load(Ordering::SeqCst) == 80).await;

	assert_eq!(Count.load(Ordering::SeqCst), 80);

	Scheduler.Stop().await;
}

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::Queue::Prioritized::Trait as _;

use crate::Scheduler;

use crate::Task;

use super::super::Support::Wait::Fn as Wait;
