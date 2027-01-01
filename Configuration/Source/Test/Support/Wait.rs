//! # Echo::Test::Support::Wait: wait until a condition holds, or fail after a bounded number of polls

/// Wait until `Done` is true, or fail after a bounded number of polls.
pub(crate) async fn Fn(Done:impl Fn() -> bool) {

	for _ in 0..400 {
		if Done() {
			return;
		}

		tokio::time::sleep(std::time::Duration::from_millis(5)).await;
	}

	panic!("timed out waiting for the scheduler");
}
