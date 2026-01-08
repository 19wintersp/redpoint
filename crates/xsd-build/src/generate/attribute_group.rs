use anyhow::Result;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};

use super::{GenerateNamed, Identify, Names};
use crate::process::*;

pub fn macros() -> TokenStream {
	quote! {
		macro_rules! define_attribute_group {
			(
				$( #[ $doc:meta ] )*
				pub struct $ident:ident {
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

						Ok(Self {
							$( $attr, )*
							$( $group, )*
						})
					}
				}
			};
		}
	}
}

impl GenerateNamed for AttributeGroup<'_> {
	fn generate_named(self, ident: Ident, names: &Names) -> Result<TokenStream> {
		let comment = self.comment.map(|comment| quote! { #[doc = #comment] });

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

		Ok(quote! {
			define_attribute_group! {
				#comment
				pub struct #ident {
					pub attrs: {
						#( #attr_fields, )*
					},
					pub groups: {
						#( #group_fields, )*
					},
				}
			}
		})
	}
}

impl Identify for AttributeGroup<'_> {
	fn identify_name(&self) -> Result<Ident> {
		Ok(format_ident!("attribute_group"))
	}

	fn identify_type(&self) -> Result<Ident> {
		Ok(format_ident!("AttributeGroup"))
	}
}
