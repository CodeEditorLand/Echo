//! # Echo::Test::Queue::TheQueueCreatesOneContextPerWorker: the queue creates one context per worker

#[test]
fn Fn() {
	let (_Queue, Contexts) = StealingQueue::Struct::<Task::Struct>::Create(3);

	assert_eq!(Contexts.len(), 3);

	for (Index, Context) in Contexts.iter().enumerate() {
		assert_eq!(Context.Identifier, Index);
	}
}

use crate::Queue::Prioritized::Trait as _;

use crate::Queue::StealingQueue;

use crate::Task;
