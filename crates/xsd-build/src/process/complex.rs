use anyhow::Result;

use super::{Item, Name, Process, get_comment, process_slice};
use crate::parse::{self, MaxOccurs, MinOccurs};

/// Complex type
pub struct ComplexType<'a> {
	/// Reference to content
	///
	/// The resolved item will be of kind ComplexContent or SimpleContent.
	pub content: Name<'a>,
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

/// Complex content
pub struct ComplexContent<'a> {
	/// Value space
	///
	/// The value space is a union of the sequences provided.
	pub sequences: Vec<Vec<ComplexContentSpace<'a>>>,
}

/// Sequence item within complex content
pub enum ComplexContentSpace<'a> {
	Choice {
		/// Reference to complex content
		///
		/// The resolved item will be of kind ComplexContent.
		choice: Name<'a>,
		#[allow(dead_code)]
		comment: Option<&'a str>,
	},
	Group {
		/// Reference to group
		///
		/// The resolved item will be of kind ContentGroup.
		group: Name<'a>,
		max_occurs: MaxOccurs,
		min_occurs: MinOccurs,
		#[allow(dead_code)]
		comment: Option<&'a str>,
	},
	Element {
		/// Reference to element
		///
		/// The resolved item will be of kind Substitution.
		element: Name<'a>,
		max_occurs: MaxOccurs,
		min_occurs: MinOccurs,
	},
	Any {
		max_occurs: MaxOccurs,
		min_occurs: MinOccurs,
	},
}

/// Group
pub struct ContentGroup<'a> {
	/// Reference to group content
	///
	/// The resolved item will be of kind ComplexContent.
	pub content: Name<'a>,
	pub comment: Option<&'a str>,
}

pub(super) fn process_complex_type_inner<'a>(
	content: &'a Option<parse::ComplexTypeContent<'a>>,
	attribute: &'a [parse::Attribute<'a>],
	attribute_group: &'a [parse::AttributeGroup<'a>],
	annotation: &'a Option<parse::Annotation>,
	children: &mut Vec<Item<'a>>,
	schema: &'a parse::Schema<'a>,
	filter_attr: &impl Fn(&parse::Attribute) -> bool,
	filter_group: &impl Fn(&parse::AttributeGroup) -> bool,
) -> Result<Item<'a>> {
	let mut attributes = process_slice(attribute, children, schema, filter_attr)?;
	let mut attribute_groups =
		process_slice(attribute_group, children, schema, filter_group)?;

	let content = match content {
		Some(parse::ComplexTypeContent::SimpleContent { content }) => {
			let (base, extra_attrs, extra_groups) = match content {
				parse::ComplexTypeSimpleContent::Restriction {
					base,
					attribute,
					attribute_group,
					annotation: _,
					// extra restrictions are ignored as they are unused in AIXM/GML
					content: _,
				} => (base, attribute, attribute_group),
				parse::ComplexTypeSimpleContent::Extension {
					base,
					attribute,
					attribute_group,
					annotation: _,
				} => (base, attribute, attribute_group),
			};

			attributes = process_slice(&extra_attrs, children, schema, filter_attr)?;
			attribute_groups =
				process_slice(&extra_groups, children, schema, filter_group)?;

			Name::from_qname(base, schema)?
		},
		Some(parse::ComplexTypeContent::ComplexContent { content }) => {
			let group = match content {
				parse::ComplexTypeComplexContent::Restriction(group) => group,
				parse::ComplexTypeComplexContent::Extension(group) => group,
			};

			attributes =
				process_slice(&group.attribute, children, schema, filter_attr)?;
			attribute_groups =
				process_slice(&group.attribute_group, children, schema, filter_group)?;

			let sequences =
				if matches!(content, parse::ComplexTypeComplexContent::Extension(..)) {
					let base = ComplexContentSpace::Choice {
						choice: Name::from_qname(&group.base, schema)?,
						comment: get_comment(&group.annotation),
					};

					match &group.content {
						Some(parse::ComplexTypeComplexModelGroupContent::Group(group)) => {
							vec![vec![base, group_content(group, children, schema)?]]
						},
						Some(parse::ComplexTypeComplexModelGroupContent::Choice(group)) => {
							let sequences = choice_content(group, children, schema)?;
							children.push(Item::ComplexContent(ComplexContent { sequences }));

							let choice = ComplexContentSpace::Choice {
								choice: Name::Child(children.len() - 1),
								comment: get_comment(&group.annotation),
							};
							vec![vec![base, choice]]
						},
						Some(parse::ComplexTypeComplexModelGroupContent::Sequence(
							group,
						)) => {
							let mut sequence = sequence_content(group, children, schema)?;
							sequence.insert(0, base);
							vec![sequence]
						},
						None => vec![vec![base]],
					}
				} else {
					match &group.content {
						Some(parse::ComplexTypeComplexModelGroupContent::Group(group)) => {
							vec![vec![group_content(group, children, schema)?]]
						},
						Some(parse::ComplexTypeComplexModelGroupContent::Choice(group)) => {
							choice_content(group, children, schema)?
						},
						Some(parse::ComplexTypeComplexModelGroupContent::Sequence(
							group,
						)) => {
							vec![sequence_content(group, children, schema)?]
						},
						None => vec![vec![]],
					}
				};

			children.push(Item::ComplexContent(ComplexContent { sequences }));
			Name::Child(children.len() - 1)
		},
		ur_type => {
			let sequences = match ur_type {
				Some(parse::ComplexTypeContent::Group(group)) => {
					vec![vec![group_content(group, children, schema)?]]
				},
				Some(parse::ComplexTypeContent::Choice(group)) => {
					choice_content(group, children, schema)?
				},
				Some(parse::ComplexTypeContent::Sequence(group)) => {
					vec![sequence_content(group, children, schema)?]
				},
				None => vec![vec![]],
				_ => unreachable!(),
			};

			children.push(Item::ComplexContent(ComplexContent { sequences }));
			Name::Child(children.len() - 1)
		},
	};

	Ok(Item::ComplexType(ComplexType {
		content,
		attributes,
		attribute_groups,
		comment: get_comment(annotation),
	}))
}

pub(super) fn process_content_group_inner<'a>(
	content: &'a parse::GroupContent<'a>,
	annotation: &'a Option<parse::Annotation>,
	children: &mut Vec<Item<'a>>,
	schema: &'a parse::Schema<'a>,
) -> Result<Item<'a>> {
	let sequences = match content {
		parse::GroupContent::Choice(group) => {
			choice_content(group, children, schema)?
		},
		parse::GroupContent::Sequence(group) => {
			vec![sequence_content(group, children, schema)?]
		},
	};
	children.push(Item::ComplexContent(ComplexContent { sequences }));

	Ok(Item::ContentGroup(ContentGroup {
		content: Name::Child(children.len() - 1),
		comment: get_comment(annotation),
	}))
}

fn group_content<'a>(
	group: &'a parse::Group<'a>,
	_children: &mut Vec<Item<'a>>,
	schema: &'a parse::Schema<'a>,
) -> Result<ComplexContentSpace<'a>> {
	Ok(ComplexContentSpace::Group {
		group: Name::from_qname(&group.reference, schema)?,
		max_occurs: group.max_occurs,
		min_occurs: group.min_occurs,
		comment: get_comment(&group.annotation),
	})
}

fn choice_content<'a>(
	group: &'a parse::ModelGroup<'a>,
	children: &mut Vec<Item<'a>>,
	schema: &'a parse::Schema<'a>,
) -> Result<Vec<Vec<ComplexContentSpace<'a>>>> {
	let mut choice = Vec::new();

	for model in &group.content {
		match model {
			parse::ModelGroupContent::Element(element) => {
				choice.push(vec![element_content(element, children, schema)?]);
			},
			parse::ModelGroupContent::Group(group) => {
				choice.push(vec![group_content(group, children, schema)?]);
			},
			parse::ModelGroupContent::Choice(group) => {
				choice.append(&mut choice_content(group, children, schema)?);
			},
			parse::ModelGroupContent::Sequence(group) => {
				choice.push(sequence_content(group, children, schema)?);
			},
			parse::ModelGroupContent::Any {
				max_occurs,
				min_occurs,
			} => {
				choice.push(vec![ComplexContentSpace::Any {
					max_occurs: *max_occurs,
					min_occurs: *min_occurs,
				}]);
			},
		}
	}

	if group.min_occurs != MinOccurs(1) || group.max_occurs != MaxOccurs::Fixed(1)
	{
		children.push(Item::ComplexContent(ComplexContent { sequences: choice }));
		children.push(Item::ContentGroup(ContentGroup {
			content: Name::Child(children.len() - 1),
			comment: None,
		}));

		Ok(vec![vec![ComplexContentSpace::Group {
			group: Name::Child(children.len() - 1),
			max_occurs: group.max_occurs,
			min_occurs: group.min_occurs,
			comment: None,
		}]])
	} else {
		Ok(choice)
	}
}

fn sequence_content<'a>(
	group: &'a parse::ModelGroup<'a>,
	children: &mut Vec<Item<'a>>,
	schema: &'a parse::Schema<'a>,
) -> Result<Vec<ComplexContentSpace<'a>>> {
	let mut sequence = Vec::new();

	for model in &group.content {
		match model {
			parse::ModelGroupContent::Element(element) => {
				sequence.push(element_content(element, children, schema)?);
			},
			parse::ModelGroupContent::Group(group) => {
				sequence.push(group_content(group, children, schema)?);
			},
			parse::ModelGroupContent::Choice(group) => {
				let sequences = choice_content(group, children, schema)?;
				children.push(Item::ComplexContent(ComplexContent { sequences }));

				sequence.push(ComplexContentSpace::Choice {
					choice: Name::Child(children.len() - 1),
					comment: get_comment(&group.annotation),
				});
			},
			parse::ModelGroupContent::Sequence(group) => {
				sequence.append(&mut sequence_content(group, children, schema)?);
			},
			parse::ModelGroupContent::Any {
				max_occurs,
				min_occurs,
			} => {
				sequence.push(ComplexContentSpace::Any {
					max_occurs: *max_occurs,
					min_occurs: *min_occurs,
				});
			},
		}
	}

	if group.min_occurs != MinOccurs(1) || group.max_occurs != MaxOccurs::Fixed(1)
	{
		if sequence.len() == 1 {
			match &mut sequence[0] {
				ComplexContentSpace::Group {
					max_occurs,
					min_occurs,
					..
				}
				| ComplexContentSpace::Element {
					max_occurs,
					min_occurs,
					..
				} => {
					*max_occurs *= group.max_occurs;
					*min_occurs *= group.min_occurs;
					Ok(sequence)
				},
				_ => {
					children.push(Item::ComplexContent(ComplexContent {
						sequences: vec![sequence],
					}));
					children.push(Item::ContentGroup(ContentGroup {
						content: Name::Child(children.len() - 1),
						comment: None,
					}));

					Ok(vec![ComplexContentSpace::Group {
						group: Name::Child(children.len() - 1),
						max_occurs: group.max_occurs,
						min_occurs: group.min_occurs,
						comment: None,
					}])
				},
			}
		} else {
			unimplemented!()
		}
	} else {
		Ok(sequence)
	}
}

fn element_content<'a>(
	element: &'a parse::Element<'a>,
	children: &mut Vec<Item<'a>>,
	schema: &'a parse::Schema<'a>,
) -> Result<ComplexContentSpace<'a>> {
	Ok(ComplexContentSpace::Element {
		element: element.process(children, schema)?,
		max_occurs: element.max_occurs,
		min_occurs: element.min_occurs,
	})
}
