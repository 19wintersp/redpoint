use anyhow::Result;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};

use super::{GenerateNamed, Identify, Names};
use crate::process::*;

pub fn macros() -> TokenStream {
	quote! {
		macro_rules! define_complex_type {
			(
				$( #[ $doc:meta ] )*
				pub struct $ident:ident {
					pub content: $inner_type:ty,
					pub attrs: {
						$( $attr:ident: $attr_type:ty, )*
					},
					pub groups: {
						$( $group:ident: $group_type:ty, )*
					},
				}
			) => {
				$( #[ $doc ] )*
				#[derive(Debug)]
				pub struct $ident {
					pub content: $inner_type,
					$( pub $attr: $attr_type, )*
					$( pub $group: $group_type, )*
				}

				impl _runtime::Parse for $ident {
					type Output = Self;

					fn parse<'a>(
						reader: &mut _runtime::Reader<'a>,
					) -> _runtime::ParseResult<Self> {
						$( let $attr = <$attr_type as _runtime::Parse>::parse(reader)?; )*
						$( let $group = <$group_type as _runtime::Parse>::parse(reader)?; )*
						let content = <$inner_type as _runtime::Parse>::parse(reader)?;

						Ok(Self {
							content,
							$( $attr, )*
							$( $group, )*
						})
					}
				}

				impl _runtime::Inner for $ident {
					type Inner = <$inner_type as _runtime::Inner>::Inner;

					fn into_inner(self) -> Option<Self::Inner> {
						self.content.into_inner()
					}

					fn inner_ref(&self) -> Option<&Self::Inner> {
						self.content.inner_ref()
					}
				}
			};
		}
	}
}

impl GenerateNamed for ComplexType<'_> {
	fn generate_named(self, ident: Ident, names: &Names) -> Result<TokenStream> {
		let inner = names.identify_type(&self.content)?;

		let comment = self.comment.map(|comment| quote! { #[doc = #comment] });

		Ok(
			if self.attributes.is_empty() && self.attribute_groups.is_empty() {
				quote! {
					#comment
					pub type #ident = #inner;
				}
			} else {
				let fields = |fields: Vec<Name>| -> Result<Vec<_>> {
					fields
						.into_iter()
						.map(|field| -> Result<_> {
							let name = names.identify_name(&field)?;
							let ty = names.identify_type(&field)?;

							Ok(quote! { #name: #ty })
						})
						.collect()
				};

				let attr_fields = fields(self.attributes)?;
				let group_fields = fields(self.attribute_groups)?;

				quote! {
					define_complex_type! {
						#comment
						pub struct #ident {
							pub content: #inner,
							pub attrs: {
								#( #attr_fields, )*
							},
							pub groups: {
								#( #group_fields, )*
							},
						}
					}
				}
			},
		)
	}
}

impl Identify for ComplexType<'_> {
	fn identify_name(&self) -> Result<Ident> {
		Ok(format_ident!("value"))
	}

	fn identify_type(&self) -> Result<Ident> {
		Ok(format_ident!("Type"))
	}
}
