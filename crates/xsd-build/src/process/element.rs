use anyhow::{Result, anyhow, bail};

use super::{Item, LocalName, Name, Process, QName, get_comment};
use crate::parse;

/// Substitution head
///
/// It is guaranteed that saved substitution heads have at least one present
/// element. Abstract elements with no substitutable elements are elided.
pub struct Substitution<'a> {
	/// Substitutable elements
	///
	/// The resolved items will be of kind Element.
	pub variants: Vec<Name<'a>>,
}

/// Element
pub struct Element<'a> {
	/// Element tag
	pub tag: LocalName<'a>,
	/// Reference to type of the element
	///
	/// The resolved item will be of kind ComplexType or SimpleContent.
	pub content: Name<'a>,
	pub nillable: bool,
	pub comment: Option<&'a str>,
}

impl Process for parse::Element<'_> {
	fn process<'a>(
		&'a self,
		children: &mut Vec<Item<'a>>,
		schema: &'a parse::Schema<'a>,
	) -> Result<Name<'a>> {
		if let Some(reference) = &self.reference {
			Name::from_qname(reference, schema)
		} else {
			let item = process_element_inner(
				self
					.name
					.as_ref()
					.ok_or_else(|| anyhow!("element missing name"))?,
				&self.base,
				self.nillable,
				&self.content,
				&self.annotation,
				children,
				schema,
			)?;

			children.push(item);
			Ok(Name::Child(children.len() - 1))
		}
	}
}

impl Process for parse::ElementContent<'_> {
	fn process<'a>(
		&'a self,
		children: &mut Vec<Item<'a>>,
		schema: &'a parse::Schema<'a>,
	) -> Result<Name<'a>> {
		let item = match self {
			Self::SimpleType { content } => {
				super::process_simple_content_inner(content, &None, schema)?
			},
			Self::ComplexType {
				content,
				attribute,
				attribute_group,
			} => super::process_complex_type_inner(
				content,
				attribute,
				attribute_group,
				&None,
				children,
				schema,
				&|_| true,
				&|_| true,
			)?,
		};

		children.push(item);
		Ok(Name::Child(children.len() - 1))
	}
}

pub(super) fn process_element_inner<'a>(
	name: &'a LocalName<'a>,
	base: &'a Option<QName<'a>>,
	nillable: bool,
	content: &'a Option<parse::ElementContent<'a>>,
	annotation: &'a Option<parse::Annotation>,
	children: &mut Vec<Item<'a>>,
	schema: &'a parse::Schema<'a>,
) -> Result<Item<'a>> {
	let content = if let Some(content) = content {
		content.process(children, schema)?
	} else if let Some(base) = base {
		Name::from_qname(base, schema)?
	} else {
		bail!("element missing type or content")
	};

	Ok(Item::Element(Element {
		tag: *name,
		content,
		nillable,
		comment: get_comment(annotation),
	}))
}
