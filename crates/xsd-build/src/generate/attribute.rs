use anyhow::Result;
use proc_macro2::{Ident, Literal, TokenStream};
use quote::quote;

use super::{GenerateNamed, Identify, Names};
use crate::process::*;

impl GenerateNamed for Attribute<'_> {
	fn generate_named(self, ident: Ident, names: &Names) -> Result<TokenStream> {
		let inner = names.identify_type(&self.content)?;

		let mut comments = self
			.comment
			.map(|comment| quote! { #[doc = #comment] })
			.into_iter()
			.collect::<Vec<_>>();

		let (inner_wrap, parse) = if let Some(fixed) = self.fixed {
			let comment = format!("Always `{fixed}`.");
			comments.push(quote! { #[doc = #comment] });

			(
				inner.clone(),
				quote! {
					<#inner as _runtime::SimpleParse>::parse(#fixed)?
				},
			)
		} else {
			let key = Literal::byte_string(self.key.as_ref());
			let value = quote! {
				reader
					.tag()
					.unwrap()
					.attribute(Some(_NAMESPACE), #key)
			};

			if let Some(default) = self.default {
				let comment = format!("Defaults to `{default}`.");
				comments.push(quote! { #[doc = #comment] });

				(
					inner.clone(),
					quote! {
						<#inner as _runtime::SimpleParse>::parse(
							#value
								.unwrap_or(::std::borrow::Cow::Borrowed(#default))
								.as_ref()
						)?
					},
				)
			} else {
				(
					quote! {
						Option<#inner>
					},
					quote! {
						#value
							.map(|value| <#inner as _runtime::SimpleParse>::parse(&value))
							.transpose()?
					},
				)
			}
		};

		Ok(quote! {
			#(#comments)*
			#[derive(Debug)]
			pub struct #ident(pub #inner_wrap);

			impl _runtime::Parse for #ident {
				type Output = Self;

				fn parse<'a>(
					reader: &mut _runtime::Reader<'a>,
				) -> _runtime::ParseResult<Self> {
					Ok(Self(#parse))
				}
			}
		})
	}
}

impl Identify for Attribute<'_> {
	fn identify_name(&self) -> Result<Ident> {
		self.key.identify_name()
	}

	fn identify_type(&self) -> Result<Ident> {
		self.key.identify_type()
	}
}
