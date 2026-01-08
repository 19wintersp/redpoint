use std::collections::BTreeSet;

use anyhow::Result;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};

use super::{GenerateNamed, IdentDeduplicator, Identify, Names};
use crate::process::*;

pub fn macros() -> TokenStream {
	quote! {
		macro_rules! define_simple_content {
			(
				pub enum $ident:ident {
					$( $var:ident ( $( $var_content:tt )+ ) ),+
					$( , )?
				}
			) => {
				impl _runtime::SimpleParse for $ident {
					fn parse(content: &str) -> _runtime::ParseResult<Self> {
						$(
							if let Ok(value) = define_simple_content!(
								@parse content $var $( $var_content )+
							) {
								return Ok(value)
							}
						)+

						Err(concat!("no variants matched ", stringify!($ident)).into())
					}
				}

				impl _runtime::SimpleType for $ident {}

				_runtime::impl_simple_inner!($ident);

				define_simple_content!(@display $ident {
					$( ( $( $var_content )+ ) $var, )+
				});
			};

			( @parse $content:ident $var:ident enum $value:literal ) => {
				($content == $value).then_some(Self::$var).ok_or(())
			};
			( @parse $content:ident $var:ident type $value:ty ) => {
				<$value as _runtime::SimpleParse>::parse($content).map(Self::$var)
			};

			(
				@display $ident:ident {
					$( ( enum $val:literal ) $var:ident, )*
					$( ( type String ) $other:ident, )?
				}
			) => {
				impl ::std::fmt::Display for $ident {
					fn fmt(
						&self, f: &mut ::std::fmt::Formatter<'_>,
					) -> ::std::fmt::Result {
						write!(f, "{}", match self {
							$( Self::$var => $val, )*
							$( Self::$other(other) => return write!(f, "{other}"), )?
						})
					}
				}
			};
			(
				@display $ident:ident {
					$( ( $( $var_content:tt )+ ) $var:ident, )+
				}
			) => {};
		}
	}
}

impl GenerateNamed for SimpleContent<'_> {
	fn generate_named(self, ident: Ident, names: &Names) -> Result<TokenStream> {
		let comment = self.comment.map(|comment| quote! { #[doc = #comment] });

		Ok(if self.space.len() == 1 {
			match self.space[0] {
				SimpleContentSpace::Other(name) => {
					let ty = names.identify_type(&name)?;
					quote! {
						#comment
						pub type #ident = #ty;
					}
				},
				SimpleContentSpace::Enumeration { .. } => panic!(),
				SimpleContentSpace::List(name) => {
					let ty = names.identify_type(&name)?;
					quote! {
						#comment
						pub type #ident = _runtime::List<#ty>;
					}
				},
			}
		} else {
			let space = BTreeSet::from_iter(self.space);

			let mut dedup = IdentDeduplicator::new();

			let (type_variants, macro_variants) = space
				.into_iter()
				.map(|space| -> Result<_> {
					let variant = dedup.deduplicate(identify_space(&space, names)?);

					Ok(match space {
						SimpleContentSpace::Other(name) => {
							let ty = names.identify_type(&name)?;
							(
								quote! {
									#variant(#ty)
								},
								quote! {
									#variant(type #ty)
								},
							)
						},
						SimpleContentSpace::Enumeration { value, .. } => (
							quote! {
								#variant
							},
							quote! {
								#variant(enum #value)
							},
						),
						SimpleContentSpace::List(name) => {
							let ty = names.identify_type(&name)?;
							(
								quote! {
									#variant(_runtime::List<#ty>)
								},
								quote! {
									#variant(type _runtime::List<#ty>)
								},
							)
						},
					})
				})
				.collect::<Result<(Vec<_>, Vec<_>)>>()?;

			quote! {
				#comment
				#[derive(Debug)]
				pub enum #ident {
					#( #type_variants, )*
				}

				define_simple_content! {
					pub enum #ident {
						#( #macro_variants, )*
					}
				}
			}
		})
	}
}

impl Identify for SimpleContent<'_> {
	fn identify_name(&self) -> Result<Ident> {
		Ok(format_ident!("value"))
	}

	fn identify_type(&self) -> Result<Ident> {
		Ok(format_ident!("Type"))
	}
}

fn identify_space(space: &SimpleContentSpace, names: &Names) -> Result<Ident> {
	match space {
		SimpleContentSpace::Other(name) => names.identify_variant(name),
		SimpleContentSpace::Enumeration { value, .. } => {
			let clean_value = value.replace('-', "Neg").replace('+', "Pos");
			let cased_value = heck::AsPascalCase(&clean_value).to_string();

			if cased_value.starts_with(|c: char| c.is_ascii_digit()) {
				Ok(format_ident!("_{cased_value}"))
			} else {
				Ok(format_ident!("{cased_value}"))
			}
		},
		SimpleContentSpace::List(_) => Ok(format_ident!("List")),
	}
}
