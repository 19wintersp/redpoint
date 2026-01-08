use anyhow::Result;
use proc_macro2::{Ident, Literal, TokenStream};
use quote::{ToTokens, format_ident, quote};

use super::{GenerateNamed, IdentDeduplicator, Identify, Names};
use crate::process::*;

impl GenerateNamed for Schema<'_> {
	fn generate_named(self, ident: Ident, names: &Names) -> Result<TokenStream> {
		let namespace = Literal::byte_string(self.namespace.0);

		let mut stream = quote! {
			use super::*;

			static _NAMESPACE: _runtime::Namespace = _runtime::namespace(#namespace);
		};

		for item in self.items {
			let ident = super::identify_global(&item.name);
			item.generate_named(ident, names)?.to_tokens(&mut stream);
		}

		Ok(quote! {
			mod #ident {
				#stream
			}

			pub use #ident::*;
		})
	}
}

impl GenerateNamed for NamedItem<'_> {
	fn generate_named(self, ident: Ident, names: &Names) -> Result<TokenStream> {
		let module = heck::AsSnakeCase(ident.to_string());
		let module = if ident.to_string().starts_with('_') {
			format_ident!("_{module}")
		} else {
			format_ident!("{module}")
		};

		let mut names = Names {
			namespaces: names.namespaces,
			child_module: Some(module.clone()),
			child_names: Vec::new(),
			child_types: Vec::new(),
		};

		let mut dedup = IdentDeduplicator::new();

		for child in self.children.iter().rev() {
			names
				.child_names
				.push(dedup.deduplicate(child.identify_name()?));
			names
				.child_types
				.push(dedup.deduplicate(child.identify_type()?));
		}
		names.child_names.reverse();
		names.child_types.reverse();

		let mut stream = self.item.generate_named(ident, &names)?;

		if self.children.len() > 0 {
			let mut child_stream = quote! {
				use super::*;
			};

			names.child_module = None;

			for (child, ty) in self.children.into_iter().zip(&names.child_types) {
				child
					.generate_named(ty.clone(), &names)?
					.to_tokens(&mut child_stream);
			}

			quote! {
				pub mod #module {
					#child_stream
				}
			}
			.to_tokens(&mut stream);
		}

		Ok(stream)
	}
}

impl GenerateNamed for Item<'_> {
	fn generate_named(self, ident: Ident, names: &Names) -> Result<TokenStream> {
		match self {
			Self::Substitution(substitution) => {
				substitution.generate_named(ident, names)
			},
			Self::Element(element) => element.generate_named(ident, names),
			Self::ComplexType(complex_type) => {
				complex_type.generate_named(ident, names)
			},
			Self::SimpleContent(simple_content) => {
				simple_content.generate_named(ident, names)
			},
			Self::ComplexContent(complex_content) => {
				complex_content.generate_named(ident, names)
			},
			Self::ContentGroup(content_group) => {
				content_group.generate_named(ident, names)
			},
			Self::Attribute(attribute) => attribute.generate_named(ident, names),
			Self::AttributeGroup(attribute_group) => {
				attribute_group.generate_named(ident, names)
			},
		}
	}
}

impl Identify for Schema<'_> {
	fn identify_name(&self) -> Result<Ident> {
		self.namespace.identify_name()
	}

	fn identify_type(&self) -> Result<Ident> {
		self.identify_name()
	}
}

impl Identify for NamedItem<'_> {
	fn identify_name(&self) -> Result<Ident> {
		self.name.identify_name()
	}

	fn identify_type(&self) -> Result<Ident> {
		self.name.identify_type()
	}
}

impl Identify for Item<'_> {
	fn identify_name(&self) -> Result<Ident> {
		match self {
			Self::Substitution(substitution) => substitution.identify_name(),
			Self::Element(element) => element.identify_name(),
			Self::ComplexType(complex_type) => complex_type.identify_name(),
			Self::SimpleContent(simple_content) => simple_content.identify_name(),
			Self::ComplexContent(complex_content) => complex_content.identify_name(),
			Self::ContentGroup(content_group) => content_group.identify_name(),
			Self::Attribute(attribute) => attribute.identify_name(),
			Self::AttributeGroup(attribute_group) => attribute_group.identify_name(),
		}
	}

	fn identify_type(&self) -> Result<Ident> {
		match self {
			Self::Substitution(substitution) => substitution.identify_type(),
			Self::Element(element) => element.identify_type(),
			Self::ComplexType(complex_type) => complex_type.identify_type(),
			Self::SimpleContent(simple_content) => simple_content.identify_type(),
			Self::ComplexContent(complex_content) => complex_content.identify_type(),
			Self::ContentGroup(content_group) => content_group.identify_type(),
			Self::Attribute(attribute) => attribute.identify_type(),
			Self::AttributeGroup(attribute_group) => attribute_group.identify_type(),
		}
	}
}
