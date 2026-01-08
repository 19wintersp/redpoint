use anyhow::Result;

use super::{Item, Name, Process, get_comment};
use crate::parse;

/// Simple content (simple type)
pub struct SimpleContent<'a> {
	/// Value space
	///
	/// The value space is a union of the spaces provided.
	pub space: Vec<SimpleContentSpace<'a>>,
	pub comment: Option<&'a str>,
}

/// Value space for simple content
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SimpleContentSpace<'a> {
	/// Fixed enumeration value
	Enumeration {
		value: &'a str,
		comment: Option<&'a str>,
	},
	/// Reference to list of simple content
	///
	/// The resolved item will be of kind SimpleContent.
	///
	/// The resolved simple type will not contain more lists, but this should not
	/// affect generation.
	List(Name<'a>),
	/// Reference to inlined "other" value
	///
	/// The resolved item will be of kind SimpleContent, or a primitive.
	Other(Name<'a>),
}

impl Process for parse::SimpleType<'_> {
	fn process<'a>(
		&'a self,
		children: &mut Vec<Item<'a>>,
		schema: &'a parse::Schema<'a>,
	) -> Result<Name<'a>> {
		children.push(process_simple_content_inner(
			&self.content,
			&self.annotation,
			schema,
		)?);
		Ok(Name::Child(children.len() - 1))
	}
}

pub(super) fn process_simple_content_inner<'a>(
	stc: &'a parse::SimpleTypeContent<'a>,
	annotation: &'a Option<parse::Annotation>,
	schema: &'a parse::Schema<'a>,
) -> Result<Item<'a>> {
	Ok(Item::SimpleContent(SimpleContent {
		space: get_union(stc, schema)?,
		comment: get_comment(annotation),
	}))
}

fn get_union<'a>(
	stc: &'a parse::SimpleTypeContent<'a>,
	schema: &'a parse::Schema<'a>,
) -> Result<Vec<SimpleContentSpace<'a>>> {
	Ok(match stc {
		parse::SimpleTypeContent::Restriction { base, content } => {
			let mut choice = (content.is_empty()
				|| content.iter().any(|item| {
					!matches!(
						item,
						parse::SimpleTypeRestrictionContent::Enumeration { .. }
					)
				}))
			.then(|| Name::from_qname(base, schema).map(SimpleContentSpace::Other))
			.into_iter()
			.collect::<Result<Vec<_>>>()?;

			for item in content {
				if let parse::SimpleTypeRestrictionContent::Enumeration {
					value,
					annotation,
				} = item
				{
					choice.push(SimpleContentSpace::Enumeration {
						value: &value,
						comment: get_comment(annotation),
					});
				}
			}

			choice
		},
		parse::SimpleTypeContent::Union {
			member_types,
			content,
		} => {
			let mut choice = member_types
				.into_iter()
				.map(|name| {
					Name::from_qname(name, schema).map(SimpleContentSpace::Other)
				})
				.collect::<Result<Vec<_>>>()?;

			for simple_type in content {
				choice.extend(get_union(&simple_type.content, schema)?);
			}

			choice
		},
		parse::SimpleTypeContent::List { item_type } => {
			vec![SimpleContentSpace::List(Name::from_qname(
				item_type, schema,
			)?)]
		},
	})
}
