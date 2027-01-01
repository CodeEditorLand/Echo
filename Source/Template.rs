//! # Template: the Element index card for Echo
//!
//! ## Contract
//!
//! - `Emoji: &str`: the emoji the index card leads with (`📣`).
//! - `Template(Model: &Model) -> impl View + use<'_>`: renders `<Emoji>
//!   [**<Name>**](<URL>)` with Topcoat's `view!`.
//! - `MUST` take the name and URL from
//!   `TemplateCore::Model::TemplateCoreModelRow`, never from literals in this
//!   file.
//! - `MUST` keep the literal pieces HTML-inert; interpolated values are escaped
//!   by Topcoat.
//!
//! ## Limits
//!
//! - Renders markup only: `Maintain Template` collects this file through
//!   `Grammar::Template!`; it does not write `Land/Element/README.md` itself.

/// The emoji this Element's index card leads with.
pub const Emoji: &str = "📣";

/// Render this Element's index card.
pub fn Template(Model: &Model) -> impl View + use<'_> {
	let cx = Cx::new();

	view! {
		(Emoji) " [**" (Model.Name.clone()) "**](" (Model.URL.clone()) ")"
	}
}

use topcoat::{
	context::Cx,
	view::{View, view},
};
use ::TemplateCore::Model::TemplateCoreModelRow as Model;
