use crate::process::*;
use super::{GenerateNamed, Identify, Names};

use anyhow::Result;

use proc_macro2::{Ident, Literal, TokenStream};

use quote::quote;

impl GenerateNamed for Element<'_> {
	fn generate_named(self, ident: Ident, names: &Names) -> Result<TokenStream> {
		let inner = names.identify_type(&self.content)?;
		let inner_wrap = if self.nillable {
			quote! { Option<#inner> }
		} else {
			inner.clone()
		};

		let tag = Literal::byte_string(self.tag.as_ref());

		let comment = self.comment
			.map(|comment| quote! { #[doc = #comment] });

		let parse = if self.nillable {
			quote! {
				if tag.is_xsi_nil() {
					None
				} else {
					Some(<#inner as _runtime::Parse>::parse(reader, registry)?)
				}
			}
		} else {
			quote! {
				<#inner as _runtime::Parse>::parse(reader, registry)?
			}
		};

		Ok(quote! {
			#comment
			#[derive(Debug)]
			pub struct #ident(pub #inner_wrap);

			impl _runtime::Parse for #ident {
				type Output = Self;

				fn match_next_element<'a>(
					reader: &mut _runtime::Reader<'a>,
				) -> _runtime::ParseResult<bool> {
					reader.match_next_element(Some(_NAMESPACE), #tag)
				}

				fn parse<'a>(
					reader: &mut _runtime::Reader<'a>,
					registry: &mut _runtime::Registry,
				) -> _runtime::ParseResult<Self> {
					if !Self::match_next_element(reader)? {
						return Err("match failed".into())
					}

					#[allow(unused)]
					let tag = reader
						.enter_element()?
						.ok_or::<_runtime::ParseError>("expected element".into())?;
					let inner = #parse;
					reader.exit_element(Some(_NAMESPACE), Some(#tag))?;
					Ok(Self(inner))
				}
			}

			impl _runtime::Inner for #ident {
				type Inner = <#inner as _runtime::Inner>::Inner;

				fn into_inner(self) -> Option<Self::Inner> {
					self.0.into_inner()
				}

				fn inner_ref(&self) -> Option<&Self::Inner> {
					self.0.inner_ref()
				}
			}
		})
	}
}

impl Identify for Element<'_> {
	fn identify_name(&self) -> Result<Ident> {
		self.tag.identify_name()
	}

	fn identify_type(&self) -> Result<Ident> {
		self.tag.identify_type()
	}
}
