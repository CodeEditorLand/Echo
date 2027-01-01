//! # Scheduler::Builder::Default: builder a pool starts from
//!
//! ## Contract
//!
//! - `Fn() -> Struct`: the builder a pool starts from; delegates to
//!   `Create::Fn`.
//!
//! ## Limits
//!
//! - An inherent constructor rather than a `Default` impl: the trait method
//!   spelling is lowercase and every identifier here is PascalCase.

impl super::SchedulerBuilder {

	/// The builder a pool starts from.
	///
	/// An inherent constructor rather than a `Default` impl: the trait
	/// method spelling is lowercase and every identifier here is PascalCase.
	pub fn Default() -> Self { Self::Create() }
}
