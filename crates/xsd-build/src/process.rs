//! Processing of raw schema collection into a single set of generable types.
//!
//! This module takes the schema-oriented data parsed by the `schema` module and
//! generates type definitions grouped by namespace. It also resolves any extant
//! inter-namespace dependencies, such as those formed by `substitutionGroup`s.

mod attribute;
mod complex;
mod element;
mod simple;

use std::collections::{HashMap, HashSet};

use anyhow::Result;
pub use attribute::*;
pub use complex::*;
pub use element::*;
use quick_xml::name::{LocalName, Namespace, QName};
pub use simple::*;

use crate::parse;

pub fn process<'a>(
	schemas: Vec<&'a parse::Schema<'a>>,
	exclude_attrs: HashSet<(Namespace, LocalName)>,
) -> Result<Vec<Schema<'a>>> {
	let mut namespaces = HashMap::new();
	let mut substitutions = HashMap::new();

	for schema in &schemas {
		namespaces
			.entry(schema.target_namespace)
			.or_insert_with(|| Schema {
				namespace: schema.target_namespace,
				items: Vec::new(),
			});
		substitutions
			.entry(schema.target_namespace)
			.or_insert_with(HashMap::<_, Vec<Name<'a>>>::new);
	}

	for schema in &schemas {
		for item in &schema.items {
			if let parse::Item::Element {
				name, substitution, ..
			} = item
			{
				if let Some(substitution) = substitution {
					let (ns_url, local) = schema.resolve(substitution)?;
					if let Some(substitutions) = substitutions.get_mut(&ns_url) {
						substitutions
							.entry(local)
							.or_default()
							.push(Name::Global(schema.target_namespace, *name));
					}
				}
			}
		}
	}

	for schema in schemas {
		let substitutions =
			substitutions.get_mut(&schema.target_namespace).unwrap();

		let filter_attr = |attr: &parse::Attribute| -> bool {
			if let Some(reference) = &attr.reference {
				if let Ok(Name::Global(namespace, local)) =
					Name::from_qname(reference, schema)
				{
					if exclude_attrs.contains(&(namespace, local)) {
						return false
					}
				}
			}

			if let Some(name) = attr.name {
				if exclude_attrs.contains(&(schema.target_namespace, name)) {
					return false
				}
			}

			true
		};
		let filter_group = |group: &parse::AttributeGroup| -> bool {
			if let Ok(Name::Global(namespace, local)) =
				Name::from_qname(&group.reference, schema)
			{
				if exclude_attrs.contains(&(namespace, local)) {
					return false
				}
			}

			true
		};

		for item in &schema.items {
			let mut children = Vec::new();

			let (name, item) = match item {
				parse::Item::SimpleType {
					name,
					content,
					annotation,
				} => (
					*name,
					process_simple_content_inner(content, annotation, schema)?,
				),
				parse::Item::ComplexType {
					name,
					is_abstract: _,
					content,
					attribute,
					attribute_group,
					annotation,
				} => (
					*name,
					process_complex_type_inner(
						content,
						attribute,
						attribute_group,
						annotation,
						&mut children,
						schema,
						&filter_attr,
						&filter_group,
					)?,
				),
				parse::Item::Element {
					name,
					base,
					nillable,
					substitution: _,
					is_abstract,
					content,
					annotation,
				} => {
					let mut variants = substitutions.remove(name).unwrap_or_default();

					if *is_abstract {
						(*name, Item::Substitution(Substitution { variants }))
					} else {
						let element = process_element_inner(
							name,
							base,
							*nillable,
							content,
							annotation,
							&mut children,
							schema,
						)?;

						if variants.is_empty() {
							(*name, element)
						} else {
							children.push(element);
							variants.insert(0, Name::Child(children.len() - 1));

							(*name, Item::Substitution(Substitution { variants }))
						}
					}
				},
				parse::Item::Group {
					name,
					content,
					annotation,
				} => (
					*name,
					process_content_group_inner(
						content,
						annotation,
						&mut children,
						schema,
					)?,
				),
				parse::Item::Attribute {
					name,
					base,
					default,
					fixed,
					content,
					annotation,
				} => (
					*name,
					process_attribute_inner(
						name,
						base,
						default,
						fixed,
						content,
						annotation,
						&mut children,
						schema,
					)?,
				),
				parse::Item::AttributeGroup {
					name,
					attribute,
					attribute_group,
					annotation,
				} => (
					*name,
					process_attribute_group_inner(
						attribute,
						attribute_group,
						annotation,
						&mut children,
						schema,
						&filter_attr,
						&filter_group,
					)?,
				),
				parse::Item::Other => continue,
			};

			namespaces
				.get_mut(&schema.target_namespace)
				.unwrap()
				.items
				.push(NamedItem {
					name,
					item,
					children,
				});
		}
	}

	Ok(namespaces.into_values().collect())
}

/// Total resolved contents of a schema namespace
pub struct Schema<'a> {
	pub namespace: Namespace<'a>,
	pub items: Vec<NamedItem<'a>>,
}

pub struct NamedItem<'a> {
	pub name: LocalName<'a>,
	pub item: Item<'a>,
	pub children: Vec<Item<'a>>,
}

pub enum Item<'a> {
	Substitution(Substitution<'a>),
	Element(Element<'a>),
	ComplexType(ComplexType<'a>),
	SimpleContent(SimpleContent<'a>),
	ComplexContent(ComplexContent<'a>),
	ContentGroup(ContentGroup<'a>),
	Attribute(Attribute<'a>),
	AttributeGroup(AttributeGroup<'a>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Name<'a> {
	Primitive(Primitive),
	Global(Namespace<'a>, LocalName<'a>),
	Child(usize),
}

impl<'a> Name<'a> {
	fn from_qname(
		name: &QName<'a>,
		schema: &'a parse::Schema<'a>,
	) -> Result<Self> {
		Primitive::from_xsd(&name.0)
			.map(Self::Primitive)
			.map(Ok)
			.unwrap_or_else(|| {
				let (namespace, local) = schema.resolve(name)?;
				Ok(Self::Global(namespace, local))
			})
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Primitive {
	#[allow(unused)]
	Unit,
	Boolean,
	UnsignedInteger,
	SignedInteger,
	Float,
	String,
}

impl Primitive {
	fn from_xsd(name: &[u8]) -> Option<Self> {
		match name {
			b"boolean" => Some(Self::Boolean),
			b"nonNegativeInteger"
			| b"positiveInteger"
			| b"unsignedLong"
			| b"unsignedInt"
			| b"unsignedShort"
			| b"unsignedByte" => Some(Self::UnsignedInteger),
			b"integer"
			| b"nonPositiveInteger"
			| b"negativeInteger"
			| b"long"
			| b"int"
			| b"short"
			| b"byte" => Some(Self::SignedInteger),
			b"float" | b"double" | b"decimal" => Some(Self::Float),
			b"duration" | b"dateTime" | b"time" | b"date" | b"gYearMonth"
			| b"gYear" | b"gMonthDay" | b"gDay" | b"gMonth" | b"string"
			| b"normalizedString" | b"token" | b"language" | b"Name" | b"NCName"
			| b"ID" | b"base64Binary" | b"hexBinary" | b"anyURI" | b"QName" => {
				Some(Self::String)
			},
			_ => None,
		}
	}
}

trait Process {
	fn process<'a>(
		&'a self,
		children: &mut Vec<Item<'a>>,
		schema: &'a parse::Schema<'a>,
	) -> Result<Name<'a>>;
}

fn process_slice<'a, T: Process>(
	slice: &'a [T],
	children: &mut Vec<Item<'a>>,
	schema: &'a parse::Schema<'a>,
	filter: &impl Fn(&T) -> bool,
) -> Result<Vec<Name<'a>>> {
	slice
		.iter()
		.filter(|item| filter(&item))
		.map(|item| item.process(children, schema))
		.collect()
}

fn get_comment(annotation: &Option<parse::Annotation>) -> Option<&str> {
	annotation
		.as_ref()
		.and_then(|annotation| annotation.content())
}
