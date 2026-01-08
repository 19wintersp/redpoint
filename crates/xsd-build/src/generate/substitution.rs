use anyhow::Result;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};

use super::{GenerateNamed, IdentDeduplicator, Identify, Names};
use crate::process::*;

pub fn macros() -> TokenStream {
	quote! {
		macro_rules! define_substitution {
			(
				pub enum $ident:ident {
					$( $var:ident ( $var_type:ty ) ),+
				}
			) => {
				#[derive(Debug)]
				pub enum $ident {
					$( $var (<$var_type as _runtime::Parse>::Output), )+
				}

				impl _runtime::Parse for $ident {
					type Output = Self;

					fn match_next_element<'a>(
						reader: &mut _runtime::Reader<'a>,
					) -> _runtime::ParseResult<bool> {
						Ok(
							false
							$(
								|| <$var_type as _runtime::Parse>::match_next_element(reader)?
							)+
						)
					}

					fn parse<'a>(
						reader: &mut _runtime::Reader<'a>,
					) -> _runtime::ParseResult<Self> {
						$(
							if <$var_type as _runtime::Parse>::match_next_element(reader)? {
								return Ok(Self::$var(
									<$var_type as _runtime::Parse>::parse(reader)?
								))
							}
						)+

						Err(concat!("no variants matched ", stringify!($ident)).into())
					}
				}

				_runtime::impl_simple_inner!($ident);
			};
		}
	}
}

impl GenerateNamed for Substitution<'_> {
	fn generate_named(self, ident: Ident, names: &Names) -> Result<TokenStream> {
		Ok(match self.variants.len() {
			0 => {
				quote! {
					pub type #ident = _runtime::Never;
				}
			},
			1 => {
				let member = names.identify_type(&self.variants[0])?;

				quote! {
					pub type #ident = #member;
				}
			},
			_ => {
				let mut dedup = IdentDeduplicator::new();

				let variants = self
					.variants
					.iter()
					.map(|member| -> Result<_> {
						let variant_ident =
							dedup.deduplicate(names.identify_variant(&member)?);
						let variant_inner = names.identify_type(&member)?;

						Ok(quote! {
							#variant_ident(#variant_inner)
						})
					})
					.collect::<Result<Vec<_>, _>>()?;

				quote! {
					define_substitution! {
						pub enum #ident {
							#( #variants ),*
						}
					}
				}
			},
		})
	}
}

impl Identify for Substitution<'_> {
	fn identify_name(&self) -> Result<Ident> {
		Ok(format_ident!("substitution"))
	}

	fn identify_type(&self) -> Result<Ident> {
		Ok(format_ident!("Substitution"))
	}
}
