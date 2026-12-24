//! # Echo::Test::Scheduler::LocalLowBatchDoesNotDelayAHighInjectorTask: a local low batch does not delay a high injector task

use std::sync::{Arc, Mutex};
use std::sync::atomic::AtomicBool;

use crate::Queue::Prioritized::Trait as _;

use crate::Queue::StealingQueue;

use crate::Scheduler;

use crate::Task;

#[tokio::test]
async fn Fn() {
	let (Queue, mut Contexts) =
		StealingQueue::Struct::<Task::Struct>::Create(1);

	let Order = Arc::new(Mutex::new(Vec::<u8>::new()));

	let LowOrder = Order.clone();

	Contexts[0].Local.2.push(Task::Struct::Create(
		async move {
			LowOrder.lock().expect("order lock").push(1);
		},
		Task::Priority::Enum::Low,
	));

	let HighOrder = Order.clone();

	Queue.Submit(Task::Struct::Create(
		async move {
			HighOrder.lock().expect("order lock").push(2);
		},
		Task::Priority::Enum::High,
	));

	Scheduler::Worker::Struct::Create(
		Contexts.remove(0),
		Arc::new(AtomicBool::new(false)),
	)
	.Run()
	.await;

	assert_eq!(*Order.lock().expect("order lock"), vec![2, 1]);
}
