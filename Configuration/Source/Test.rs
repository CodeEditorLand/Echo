//! # Echo::Test: tests for the Echo queue and scheduler
//!
//! ## Contract
//!
//! - `MUST` pin the crate's ordering and refusal promises: a task's rank maps
//!   to its deque, `High` runs before `Normal` before `Low`, a submitted task
//!   runs, a zero worker count still yields a usable pool, and `Stop` is
//!   idempotent.
//! - Refuses a regression when an assertion fails or `Wait` times out
//!   (mechanism: `assert_eq!` and a bounded `panic!`).
//!
//! ## Limits
//!
//! - `Wait` polls every 5 ms for at most 400 rounds (2 s); a slower machine
//!   fails the test rather than hanging.

use std::sync::{
	Arc,
	Mutex,
	atomic::{AtomicBool, Ordering},
};

use crate::{
	Queue::{Prioritized::Trait as _, Priority, StealingQueue},
	Scheduler,
	Task,
};

/// Wait until `Done` is true, or fail after a bounded number of polls.
async fn Wait(Done:impl Fn() -> bool) {
	for _ in 0..400 {
		if Done() {
			return;
		}

		tokio::time::sleep(std::time::Duration::from_millis(5)).await;
	}

	panic!("timed out waiting for the scheduler");
}

#[test]
fn a_task_ranks_its_priority_into_the_queue_level() {
	let High = Task::Struct::Create(async {}, Task::Priority::Enum::High);

	assert_eq!(High.Rank(), Priority::Enum::High);

	let Normal = Task::Struct::Create(async {}, Task::Priority::Enum::Normal);

	assert_eq!(Normal.Rank(), Priority::Enum::Normal);

	let Low = Task::Struct::Create(async {}, Task::Priority::Enum::Low);

	assert_eq!(Low.Rank(), Priority::Enum::Low);
}

#[test]
fn the_queue_creates_one_context_per_worker() {
	let (_Queue, Contexts) = StealingQueue::Struct::<Task::Struct>::Create(3);

	assert_eq!(Contexts.len(), 3);

	for (Index, Context) in Contexts.iter().enumerate() {
		assert_eq!(Context.Identifier, Index);
	}
}

#[tokio::test]
async fn a_submitted_task_runs() {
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

#[tokio::test]
async fn high_priority_runs_before_normal_and_low() {
	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	let Order = Arc::new(Mutex::new(Vec::<u8>::new()));

	// Submitted synchronously, before the current-thread runtime polls the
	// worker, so the worker finds all three in its injectors on its first
	// pass and must pick High, then Normal, then Low.
	for (Label, Priority) in [
		(1u8, Task::Priority::Enum::Low),
		(2u8, Task::Priority::Enum::Normal),
		(3u8, Task::Priority::Enum::High),
	] {
		let Order = Order.clone();

		Scheduler.Submit(
			async move {
				Order.lock().expect("order lock").push(Label);
			},
			Priority,
		);
	}

	let Snapshot = Order.clone();

	Wait(|| Snapshot.lock().expect("order lock").len() == 3).await;

	let Seen = Order.lock().expect("order lock").clone();

	assert_eq!(Seen, vec![3, 2, 1]);

	Scheduler.Stop().await;
}

#[tokio::test]
async fn a_zero_worker_count_falls_back_to_a_usable_pool() {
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

#[tokio::test]
async fn stop_is_idempotent() {
	let mut Scheduler =
		Scheduler::Builder::Struct::Create().WithWorkerCount(1).Build();

	Scheduler.Stop().await;

	// The second stop sees the flag already false and returns without waiting.
	Scheduler.Stop().await;
}
