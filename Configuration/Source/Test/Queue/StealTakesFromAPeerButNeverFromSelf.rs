//! # Echo::Test::Queue::StealTakesFromAPeerButNeverFromSelf: a worker steals from a peer but never from itself

#[test]
fn Fn() {
	let (_Queue, mut Contexts) =
		StealingQueue::Struct::<Task::Struct>::Create(2);

	Contexts[1]
		.Local
		.0
		.push(Task::Struct::Create(async {}, Task::Priority::Enum::High));

	assert_eq!(
		Contexts[0]
			.Steal(
				&Contexts[0].Share.Injector.0,
				&Contexts[0].Share.Stealer.0,
				&Contexts[0].Local.0,
			)
			.expect("peer task is stealable")
			.Priority,
		Task::Priority::Enum::High
	);

	// A task only in this worker's own deque must not be stolen by itself.
	Contexts[0]
		.Local
		.0
		.push(Task::Struct::Create(async {}, Task::Priority::Enum::High));

	assert!(
		Contexts[0]
			.Steal(
				&Contexts[0].Share.Injector.0,
				&Contexts[0].Share.Stealer.0,
				&Contexts[0].Local.0,
			)
			.is_none()
	);
}

use crate::Queue::Prioritized::Trait as _;

use crate::Queue::StealingQueue;

use crate::Task;
