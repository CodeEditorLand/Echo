//! # Echo::Assembly: the Echo Element's Materia assembly
//!
//! ## What this is
//!
//! The `Materia::Assembly` for Echo: the materials it implements, the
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

use Backplane::Backplane as Graph_Type;
use Materia::{Assembly as Declaration_Type, Catalogue::Division, Material};

/// The materials Echo implements.
pub fn Materials() -> Vec<Material> {
	vec![
		Material::New("Task", Division::Motion, "Enqueue", "job", "task"),
		Material::New("Queue", Division::Motion, "Schedule", "task", "task"),
		Material::New("Scheduler", Division::Motion, "Invoke", "task", "unit"),
	]
}

/// The Division/Operation address of each material Echo implements.
pub fn Addresses() -> Vec<String> { Materia::Addresses(&Materials()) }

/// Echo's assembly over its materials.
pub fn Declaration() -> Declaration_Type {
	Declaration_Type::From_Materials(
		"Echo",
		&Materials(),
		&["clock"],
		&["scheduler"],
	)
}

/// Fold Echo's assembly into a backplane graph.
pub fn Graph() -> Result<Graph_Type, String> {
	let Declaration = Declaration();

	let Out = Backplane::Assembly_Graph(
		&Declaration.Name,
		&Declaration.Materials,
		&Declaration.Requires,
		&Declaration.Provides,
	)
	.map_err(|Why| Why.Text())?;

	Out.Validate()?;

	Ok(Out)
}
