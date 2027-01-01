//! # Echo::Assembly: the Echo Element's Composite assembly
//!
//! ## Contract
//!
//! - Declares the `Composite::Material::Assembly::MaterialAssembly` for Echo
//!   through `Compositional::Element_Assembly!`: materials `Task`, `Queue` and
//!   `Scheduler`, required provider `clock`, provided key `scheduler`.
//! - `MUST` name every material with a `Division`, an `Operation` and its input
//!   and output fields.
//! - Refuses a material whose `Operation` is outside its `Division`, an unnamed
//!   material or a duplicate key when the assembly graph folds (mechanism:
//!   `Compositional::Element_Assembly!` validation).
//!
//! ## Limits
//!
//! - Holds no definition of its own: this file only names the declaration the
//!   backplane folds and validates.

Compositional::Element_Assembly! {
	Name: "Echo",

	Materials: [
		("Task", Motion, "Enqueue", "job", "task"),

		("Queue", Motion, "Schedule", "task", "task"),

		("Scheduler", Motion, "Invoke", "task", "unit")
	],

	Requires: ["clock"],

	Provides: ["scheduler"],
}
