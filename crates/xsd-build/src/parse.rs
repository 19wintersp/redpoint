//! Type definitions for parsing the schema XSD files.
//!
//! This module provides structures, laid out according to the structure of XSD
//! files, which are used to parse a raw representation of the XML schema.
#![allow(dead_code)] // tempy

use std::fmt::{self, Formatter};
use std::ops::{Mul, MulAssign};

use anyhow::{Result, anyhow};
use quick_xml::DeError;
use quick_xml::name::{LocalName, Namespace, PrefixDeclaration, QName};
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer};

/// Parse a source string into a schema object
pub fn parse(source: &'_ str) -> Result<Schema<'_>, Error> {
	// create serde deserialiser and parse schema contents
	let mut de = quick_xml::de::Deserializer::from_str(source);
	match Schema::deserialize(&mut de) {
		Ok(mut schema) => {
			// get all prefixes for later namespace resolution
			schema.namespaces = de
				.get_ref()
				.get_ref()
				.prefixes()
				.map(|(prefix, namespace)| {
					(
						if let PrefixDeclaration::Named(name) = prefix {
							Some(name.to_vec())
						} else {
							None
						},
						namespace.0.to_vec(),
					)
				})
				.collect();

			Ok(schema)
		},
		Err(error) => {
			// deserialisation failed: return error with (approximate) position
			Err(Error {
				error,
				offset: de.get_ref().get_ref().buffer_position(),
			})
		},
	}
}

#[derive(Debug)]
pub struct Error {
	pub error: DeError,
	/// Byte offset into source buffer
	pub offset: u64,
}

/// Top-level `<schema>` element
#[derive(Debug, Deserialize)]
pub struct Schema<'a> {
	#[serde(borrow, rename = "$value")]
	pub items: Vec<Item<'a>>,
	#[serde(borrow, rename = "@targetNamespace")]
	pub target_namespace: Namespace<'a>,
	/// Map of prefixes to namespaces
	///
	/// The `None` prefix is the default global prefix.
	#[serde(skip_deserializing)]
	pub namespaces: Vec<(Option<Vec<u8>>, Vec<u8>)>,
}

impl Schema<'_> {
	pub fn resolve<'a, 'b>(
		&'a self,
		name: &QName<'b>,
	) -> Result<(Namespace<'a>, LocalName<'b>)> {
		let (local, prefix) = name.decompose();
		self
			.namespaces
			.iter()
			.find(|(prefix_, _)| {
				prefix.as_ref().map(|p| p.as_ref())
					== prefix_.as_ref().map(|v| v.as_slice())
			})
			.ok_or(anyhow!("missing namespace for {prefix:?}"))
			.map(|(_, namespace)| (Namespace(namespace.as_slice()), local))
	}
}

/// `<annotation>` element
#[derive(Debug, Deserialize)]
pub struct Annotation {
	// this layout is a bit of a fudge which doesn't generalise well, but supports
	// the use of the element as by AIXM
	documentation: Option<String>,
	appinfo: Option<AnnotationAppinfo>,
}

impl Annotation {
	/// Get the human-readable content of this annotation
	pub fn content(&self) -> Option<&str> {
		self
			.documentation
			.as_ref()
			.or(
				self
					.appinfo
					.as_ref()
					.and_then(|appinfo| appinfo.description.as_ref()),
			)
			.map(|s| s.as_str())
	}
}

#[derive(Debug, Deserialize)]
struct AnnotationAppinfo {
	// <gml:description>
	description: Option<String>,
}

/// Child of top-level `<schema>` element
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Item<'a> {
	/// `<simpleType>` element
	SimpleType {
		#[serde(borrow, rename = "@name")]
		name: LocalName<'a>,
		#[serde(rename = "$value")]
		content: SimpleTypeContent<'a>,
		annotation: Option<Annotation>,
	},
	/// `<complexType>` element
	///
	/// The `<anyAttribute>` element is not supported.
	ComplexType {
		#[serde(borrow, rename = "@name")]
		name: LocalName<'a>,
		#[serde(default, rename = "@abstract")]
		is_abstract: bool,
		#[serde(borrow, default, rename = "$value")]
		content: Option<ComplexTypeContent<'a>>,
		/// only valid with model groups
		#[serde(borrow, default)]
		attribute: Vec<Attribute<'a>>,
		/// only valid with model groups
		#[serde(borrow, default, rename = "attributeGroup")]
		attribute_group: Vec<AttributeGroup<'a>>,
		annotation: Option<Annotation>,
	},
	/// `<element>` element
	Element {
		#[serde(borrow, rename = "@name")]
		name: LocalName<'a>,
		#[serde(borrow, default, rename = "@type")]
		base: Option<QName<'a>>,
		#[serde(default, rename = "@nillable")]
		nillable: bool,
		#[serde(borrow, default, rename = "@substitutionGroup")]
		substitution: Option<QName<'a>>,
		#[serde(default, rename = "@abstract")]
		is_abstract: bool,
		#[serde(borrow, default, rename = "$value")]
		content: Option<ElementContent<'a>>,
		annotation: Option<Annotation>,
	},
	/// `<group>` element
	Group {
		#[serde(borrow, rename = "@name")]
		name: LocalName<'a>,
		#[serde(borrow, rename = "$value")]
		content: GroupContent<'a>,
		annotation: Option<Annotation>,
	},
	/// `<attribute>` element
	Attribute {
		#[serde(borrow, rename = "@name")]
		name: LocalName<'a>,
		#[serde(borrow, default, rename = "@type")]
		base: Option<QName<'a>>,
		#[serde(default, rename = "@default")]
		default: Option<String>,
		#[serde(default, rename = "@fixed")]
		fixed: Option<String>,
		#[serde(borrow, default, rename = "$value")]
		content: Option<SimpleType<'a>>,
		annotation: Option<Annotation>,
	},
	/// `<attributeGroup>` element
	AttributeGroup {
		#[serde(borrow, rename = "@name")]
		name: LocalName<'a>,
		#[serde(borrow, default)]
		attribute: Vec<Attribute<'a>>,
		#[serde(borrow, default, rename = "attributeGroup")]
		attribute_group: Vec<AttributeGroup<'a>>,
		annotation: Option<Annotation>,
	},
	#[serde(other)]
	Other,
}

/// `<attribute>` element (excluding immediate children of `<schema>`)
#[derive(Debug, Deserialize)]
pub struct Attribute<'a> {
	#[serde(borrow, default, rename = "@name")]
	pub name: Option<LocalName<'a>>,
	#[serde(borrow, default, rename = "@ref")]
	pub reference: Option<QName<'a>>,
	#[serde(borrow, default, rename = "@type")]
	pub base: Option<QName<'a>>,
	#[serde(default, rename = "@default")]
	pub default: Option<String>,
	#[serde(default, rename = "@fixed")]
	pub fixed: Option<String>,
	#[serde(borrow, default, rename = "$value")]
	pub content: Option<SimpleType<'a>>,
	pub annotation: Option<Annotation>,
}

/// `<attributeGroup>` element (excluding immediate children of `<schema>`)
#[derive(Debug, Deserialize)]
pub struct AttributeGroup<'a> {
	#[serde(borrow, rename = "@ref")]
	pub reference: QName<'a>,
}

/// `<simpleType>` element (excluding immediate children of `<schema>`)
#[derive(Debug, Deserialize)]
pub struct SimpleType<'a> {
	#[serde(borrow, rename = "$value")]
	pub content: SimpleTypeContent<'a>,
	pub annotation: Option<Annotation>,
}

/// Child of `<simpleType>` element
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SimpleTypeContent<'a> {
	/// `<restriction>` element
	///
	/// Note that the XSD specification supports an inline simple type as content,
	/// in lieu of the `base` attribute being specified, but this is not supported
	/// here as it is not used by AIXM or GML.
	Restriction {
		#[serde(borrow, rename = "@base")]
		base: QName<'a>,
		#[serde(default, rename = "$value")]
		content: Vec<SimpleTypeRestrictionContent>,
	},
	/// `<union>` element
	Union {
		#[serde(borrow, default, rename = "@memberTypes")]
		member_types: Vec<QName<'a>>,
		#[serde(borrow, default, rename = "$value")]
		content: Vec<SimpleType<'a>>,
	},
	/// `<list>` element
	///
	/// Note that the XSD specification supports an inline simple type as content,
	/// in lieu of the `itemType` attribute being specified, but this is not
	/// supported here as it is not used by AIXM or GML.
	List {
		#[serde(rename = "@itemType")]
		item_type: QName<'a>,
	},
}

/// Child of `<restriction>` element
///
/// This enum does not support the majority of available restrictions, since the
/// eventual output for which this is a precursor will not have any means of
/// specifying granular type restrictions. The `<enumeration>` element is
/// supported to allow generation of Rust enumerations, and the `<pattern>`
/// element specifically for AIXM's `OTHER:*` variants.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SimpleTypeRestrictionContent {
	/// `<enumeration>` element
	Enumeration {
		#[serde(rename = "@value")]
		value: String,
		#[serde(rename = "$value")]
		annotation: Option<Annotation>,
	},
	/// `<pattern>` element
	Pattern {
		#[serde(rename = "@value")]
		value: String,
		#[serde(rename = "$value")]
		annotation: Option<Annotation>,
	},
	#[serde(other)]
	Other,
}

/// Child of `<complexType>` element
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ComplexTypeContent<'a> {
	/// `<simpleContent>` element
	SimpleContent {
		#[serde(borrow, rename = "$value")]
		content: ComplexTypeSimpleContent<'a>,
	},
	/// `<complexContent>` element
	ComplexContent {
		#[serde(borrow, rename = "$value")]
		content: ComplexTypeComplexContent<'a>,
	},
	/// `<group>` element
	Group(Group<'a>),
	/* /// `<all>` element
	All(All<'a>), */
	/// `<choice>` element
	Choice(ModelGroup<'a>),
	/// `<sequence>` element
	Sequence(ModelGroup<'a>),
}

/// Child of `<simpleContent>` element
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ComplexTypeSimpleContent<'a> {
	/// `<restriction>` element
	///
	/// Note that the XSD specification supports an inline simple type as content,
	/// in lieu of the `base` attribute being specified, but this is not supported
	/// here as it is not used by AIXM or GML.
	///
	/// The `<anyAttribute>` element is not supported.
	Restriction {
		#[serde(borrow, rename = "@base")]
		base: QName<'a>,
		#[serde(default, rename = "$value")]
		content: Vec<SimpleTypeRestrictionContent>,
		#[serde(borrow, default)]
		attribute: Vec<Attribute<'a>>,
		#[serde(borrow, default, rename = "attributeGroup")]
		attribute_group: Vec<AttributeGroup<'a>>,
		annotation: Option<Annotation>,
	},
	/// `<extension>` element
	///
	/// The `<anyAttribute>` element is not supported.
	Extension {
		#[serde(borrow, rename = "@base")]
		base: QName<'a>,
		#[serde(borrow, default)]
		attribute: Vec<Attribute<'a>>,
		#[serde(borrow, default, rename = "attributeGroup")]
		attribute_group: Vec<AttributeGroup<'a>>,
		annotation: Option<Annotation>,
	},
}

/// Child of `<complexContent>` element
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ComplexTypeComplexContent<'a> {
	/// `<restriction>` element
	#[serde(borrow)]
	Restriction(ComplexTypeComplexModelGroup<'a>),
	/// `<extension>` element
	#[serde(borrow)]
	Extension(ComplexTypeComplexModelGroup<'a>),
}

/// `<restriction>` or `<extension>` element within `<complexContent>`
#[derive(Debug, Deserialize)]
pub struct ComplexTypeComplexModelGroup<'a> {
	#[serde(borrow, rename = "@base")]
	pub base: QName<'a>,
	#[serde(borrow, default, rename = "$value")]
	pub content: Option<ComplexTypeComplexModelGroupContent<'a>>,
	#[serde(borrow, default)]
	pub attribute: Vec<Attribute<'a>>,
	#[serde(borrow, default, rename = "attributeGroup")]
	pub attribute_group: Vec<AttributeGroup<'a>>,
	pub annotation: Option<Annotation>,
}

/// Child of `<restriction>` or `<extension>` element within `<complexContent>`
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ComplexTypeComplexModelGroupContent<'a> {
	/// `<group>` element
	#[serde(borrow)]
	Group(Group<'a>),
	/* /// `<all>` element
	#[serde(borrow)]
	All(All<'a>), */
	/// `<choice>` element
	#[serde(borrow)]
	Choice(ModelGroup<'a>),
	/// `<sequence>` element
	#[serde(borrow)]
	Sequence(ModelGroup<'a>),
}

/// `<group>` element (excluding immediate children of `<schema>`)
#[derive(Debug, Deserialize)]
pub struct Group<'a> {
	#[serde(default, rename = "@maxOccurs")]
	pub max_occurs: MaxOccurs,
	#[serde(default, rename = "@minOccurs")]
	pub min_occurs: MinOccurs,
	#[serde(borrow, rename = "@ref")]
	pub reference: QName<'a>,
	pub annotation: Option<Annotation>,
}

/// Child of `<group>` element
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GroupContent<'a> {
	/* /// `<all>` element
	#[serde(borrow)]
	All(All<'a>), */
	/// `<choice>` element
	#[serde(borrow)]
	Choice(ModelGroup<'a>),
	/// `<sequence>` element
	#[serde(borrow)]
	Sequence(ModelGroup<'a>),
}

/* /// `<all>` element
#[derive(Debug, Deserialize)]
pub struct All<'a> {
	#[serde(borrow, default, rename = "$value")]
	pub content: Vec<Element<'a>>,
	pub annotation: Option<Annotation>,
} */

/// `<choice>` or `<sequence>` element
#[derive(Debug, Deserialize)]
pub struct ModelGroup<'a> {
	#[serde(default, rename = "@maxOccurs")]
	pub max_occurs: MaxOccurs,
	#[serde(default, rename = "@minOccurs")]
	pub min_occurs: MinOccurs,
	#[serde(borrow, default, rename = "$value")]
	pub content: Vec<ModelGroupContent<'a>>,
	pub annotation: Option<Annotation>,
}

/// Child of `<choice>` or `<sequence>` element
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ModelGroupContent<'a> {
	/// `<element>` element
	#[serde(borrow)]
	Element(Element<'a>),
	/// `<group>` element
	#[serde(borrow)]
	Group(Group<'a>),
	/// `<choice>` element
	#[serde(borrow)]
	Choice(ModelGroup<'a>),
	/// `<sequence>` element
	#[serde(borrow)]
	Sequence(ModelGroup<'a>),
	/// `<any>` element
	Any {
		#[serde(default, rename = "@maxOccurs")]
		max_occurs: MaxOccurs,
		#[serde(default, rename = "@minOccurs")]
		min_occurs: MinOccurs,
	},
}

/// `<element>` element (excluding immediate children of `<schema>`)
///
/// The `<unique>`, `<key>`, and `<keyref>` elements are not used by AIXM or GML
/// and are thus not supported.
#[derive(Debug, Deserialize)]
pub struct Element<'a> {
	#[serde(borrow, default, rename = "@name")]
	pub name: Option<LocalName<'a>>,
	#[serde(borrow, default, rename = "@type")]
	pub base: Option<QName<'a>>,
	#[serde(default, rename = "@nillable")]
	pub nillable: bool,
	#[serde(borrow, default, rename = "@ref")]
	pub reference: Option<QName<'a>>,
	#[serde(default, rename = "@maxOccurs")]
	pub max_occurs: MaxOccurs,
	#[serde(default, rename = "@minOccurs")]
	pub min_occurs: MinOccurs,
	#[serde(borrow, default, rename = "$value")]
	pub content: Option<ElementContent<'a>>,
	pub annotation: Option<Annotation>,
}

/// Child of `<element>` element
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ElementContent<'a> {
	SimpleType {
		#[serde(rename = "$value")]
		content: SimpleTypeContent<'a>,
	},
	ComplexType {
		#[serde(borrow, default, rename = "$value")]
		content: Option<ComplexTypeContent<'a>>,
		/// only valid with model groups
		#[serde(borrow, default)]
		attribute: Vec<Attribute<'a>>,
		/// only valid with model groups
		#[serde(borrow, default, rename = "attributeGroup")]
		attribute_group: Vec<AttributeGroup<'a>>,
	},
}

/// A non-negative integer representing the minimum required occurrences of a
/// given element.
///
/// Defaults to 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(transparent)]
pub struct MinOccurs(pub usize);

impl Default for MinOccurs {
	fn default() -> Self {
		Self(1)
	}
}

impl Mul for MinOccurs {
	type Output = Self;

	fn mul(self, rhs: Self) -> Self {
		Self(self.0 * rhs.0)
	}
}

impl MulAssign for MinOccurs {
	fn mul_assign(&mut self, rhs: Self) {
		self.0 *= rhs.0;
	}
}

/// A non-negative integer, or infinity, representing the maximum allowed
/// occurences of a given element.
///
/// Defaults to 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MaxOccurs {
	Unbounded,
	Fixed(usize),
}

impl Default for MaxOccurs {
	fn default() -> Self {
		Self::Fixed(1)
	}
}

impl Mul for MaxOccurs {
	type Output = Self;

	fn mul(self, rhs: Self) -> Self {
		if let (Self::Fixed(lhs), Self::Fixed(rhs)) = (self, rhs) {
			Self::Fixed(lhs * rhs)
		} else {
			Self::Unbounded
		}
	}
}

impl MulAssign for MaxOccurs {
	fn mul_assign(&mut self, rhs: Self) {
		*self = *self * rhs;
	}
}

impl<'de> Deserialize<'de> for MaxOccurs {
	fn deserialize<D>(de: D) -> Result<Self, D::Error>
	where
		D: Deserializer<'de>,
	{
		struct MaxOccursVisitor;

		impl<'de> Visitor<'de> for MaxOccursVisitor {
			type Value = MaxOccurs;

			fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
				write!(f, "\"unbounded\" or non-negative integer")
			}

			fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
				if v == "unbounded" {
					Ok(MaxOccurs::Unbounded)
				} else if let Ok(n) = v.parse() {
					Ok(MaxOccurs::Fixed(n))
				} else {
					Err(E::custom("invalid integer"))
				}
			}
		}

		de.deserialize_str(MaxOccursVisitor)
	}
}
