use anyhow::{Result, anyhow, bail};

use super::{
	Item, LocalName, Name, Process, QName, get_comment, process_slice,
};
use crate::parse;

/// Attribute
pub struct Attribute<'a> {
	/// Attribute key
	pub key: LocalName<'a>,
	pub content: Name<'a>,
	/// A default value to be used in the absence of a parsed value
	///
	/// This value will be fed into the simple content parser.
	///
	/// This property is mutually-exclusive with `fixed`.
	pub default: Option<&'a str>,
	/// A fixed value to be used instead of a parsed value
	///
	/// This value will be fed into the simple content parser.
	///
	/// This property is mutually-exclusive with `default`.
	pub fixed: Option<&'a str>,
	pub comment: Option<&'a str>,
}

/// Attribute group
pub struct AttributeGroup<'a> {
	/// References to attributes
	///
	/// The resolved items are of kind Attribute.
	pub attributes: Vec<Name<'a>>,
	/// References to attribute groups
	///
	/// The resolved items will be of kind AttributeGroup.
	pub attribute_groups: Vec<Name<'a>>,
	pub comment: Option<&'a str>,
}

impl Process for parse::Attribute<'_> {
	fn process<'a>(
		&'a self,
		children: &mut Vec<Item<'a>>,
		schema: &'a parse::Schema<'a>,
	) -> Result<Name<'a>> {
		if let Some(reference) = self.reference {
			Name::from_qname(&reference, schema)
		} else {
			let item = process_attribute_inner(
				self
					.name
					.as_ref()
					.ok_or_else(|| anyhow!("attribute missing name"))?,
				&self.base,
				&self.default,
				&self.fixed,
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

impl Process for parse::AttributeGroup<'_> {
	fn process<'a>(
		&'a self,
		_children: &mut Vec<Item<'a>>,
		schema: &'a parse::Schema<'a>,
	) -> Result<Name<'a>> {
		Name::from_qname(&self.reference, schema)
	}
}

pub(super) fn process_attribute_inner<'a>(
	name: &'a LocalName<'a>,
	base: &'a Option<QName<'a>>,
	default: &'a Option<String>,
	fixed: &'a Option<String>,
	content: &'a Option<parse::SimpleType<'a>>,
	annotation: &'a Option<parse::Annotation>,
	children: &mut Vec<Item<'a>>,
	schema: &'a parse::Schema<'a>,
) -> Result<Item<'a>> {
	let content = if let Some(content) = content {
		content.process(children, schema)?
	} else if let Some(base) = base {
		Name::from_qname(base, schema)?
	} else {
		bail!("attribute missing type or content")
	};

	Ok(Item::Attribute(Attribute {
		key: *name,
		content,
		default: default.as_ref().map(String::as_str),
		fixed: fixed.as_ref().map(String::as_str),
		comment: get_comment(annotation),
	}))
}

pub(super) fn process_attribute_group_inner<'a>(
	attribute: &'a [parse::Attribute<'a>],
	attribute_group: &'a [parse::AttributeGroup<'a>],
	annotation: &'a Option<parse::Annotation>,
	children: &mut Vec<Item<'a>>,
	schema: &'a parse::Schema<'a>,
	filter_attr: &impl Fn(&parse::Attribute) -> bool,
	filter_group: &impl Fn(&parse::AttributeGroup) -> bool,
) -> Result<Item<'a>> {
	Ok(Item::AttributeGroup(AttributeGroup {
		attributes: process_slice(attribute, children, schema, filter_attr)?,
		attribute_groups: process_slice(
			attribute_group,
			children,
			schema,
			filter_group,
		)?,
		comment: get_comment(annotation),
	}))
}
