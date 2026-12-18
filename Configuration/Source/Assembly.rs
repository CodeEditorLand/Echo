//! # Echo::Assembly: the Echo Element's Composite assembly
//!
//! ## What this is
//!
//! The `Composite::Assembly` for Echo: the materials it implements, the
//! provider keys it requires and the keys it provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Echo into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

Connective::Element_Assembly! {
	Name: "Echo",

	Materials: [
		("Task", Motion, "Enqueue", "job", "task"),

		("Queue", Motion, "Schedule", "task", "task"),

		("Scheduler", Motion, "Invoke", "task", "unit")
	],

	Requires: ["clock"],

	Provides: ["scheduler"],
}
