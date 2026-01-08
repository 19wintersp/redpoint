use anyhow::Result;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::Index;

use super::{GenerateNamed, IdentDeduplicator, Identify, Names};
use crate::parse::{MaxOccurs, MinOccurs};
use crate::process::*;

pub fn macros() -> TokenStream {
	quote! {
		macro_rules! define_complex_content {
			( pub struct $ident:ident $defn:tt ) => {
				define_complex_content!(@item struct $ident $defn);

				impl _runtime::Parse for $ident {
					type Output = Self;

					fn parse<'a>(
						_reader: &mut _runtime::Reader<'a>,
					) -> _runtime::ParseResult<Self> {
						Ok(
							define_complex_content!(@parse struct (_reader) $ident | $defn)
						)
					}
				}

				define_complex_content!(@inner struct $ident $defn);
			};

			( pub enum $ident:ident $defn:tt ) => {
				define_complex_content!(@item enum $ident $defn);

				impl _runtime::Parse for $ident {
					type Output = Self;

					fn parse<'a>(
						_reader: &mut _runtime::Reader<'a>,
					) -> _runtime::ParseResult<Self> {
						define_complex_content!(@parse enum (_reader) $ident $defn);
					}
				}

				_runtime::impl_simple_inner!($ident);
			};

			// @item struct
			(
				@item struct $ident:ident {
					$( $field:ident: $field_type:ty | $field_rpt:tt, )*
				}
			) => {
				#[derive(Debug)]
				pub struct $ident {
					$(
						pub $field: define_complex_content!(@type $field_type | $field_rpt),
					)*
				}
			};
			(
				@item struct $ident:ident ( $newtype_type:ty | $newtype_rpt:tt )
			) => {
				#[derive(Debug)]
				pub struct $ident(
					pub define_complex_content!(@type $newtype_type | $newtype_rpt)
				);
			};

			// @inner struct
			(
				@inner struct $ident:ident {
					$( $field:ident: $field_type:ty | $field_rpt:tt, )*
				}
			) => {
				_runtime::impl_simple_inner!($ident);
			};
			(
				@inner struct $ident:ident ( $newtype_type:ty | $newtype_rpt:tt )
			) => {
				impl _runtime::Inner for $ident {
					type Inner = <
						define_complex_content!(@type $newtype_type | $newtype_rpt)
						as _runtime::Inner
					>::Inner;

					fn into_inner(self) -> Option<Self::Inner> {
						self.0.into_inner()
					}

					fn inner_ref(&self) -> Option<&Self::Inner> {
						self.0.inner_ref()
					}
				}
			};

			// @item enum
			(
				@item enum $ident:ident {
					$(
						$variant:ident
							$( {
								$( $field:ident: $field_type:ty | $field_rpt:tt, )*
							} )?
							$( ( $newtype_type:ty | $newtype_rpt:tt ) )?
						,
					)*
					$( 0 $empty:ident )?
				}
			) => {
				#[derive(Debug)]
				pub enum $ident {
					$(
						$variant
							$( {
								$(
									$field:
										define_complex_content!(@type $field_type | $field_rpt),
								)*
							} )?
							$( (
								define_complex_content!(@type $newtype_type | $newtype_rpt)
							) )?
						,
					)*
					$(
						$empty,
					)?
				}
			};

			// @type
			( @type $type:ty | (0usize 1usize) ) => {
				Box<Option<<$type as _runtime::Parse>::Output>>
			};
			( @type $type:ty | (1usize 1usize) ) => {
				Box<<$type as _runtime::Parse>::Output>
			};
			( @type $type:ty | ( $min:literal $max:tt ) ) => {
				Vec<<$type as _runtime::Parse>::Output>
			};

			// @parse struct
			(
				@parse struct ( $rdr:ident ) $wrap:path | {
					$( $field:ident: $field_type:ty | $field_rpt:tt, )*
				}
			) => {
				{
					$(
						let $field = define_complex_content!(
							@parse field ($rdr) $field_type | $field_rpt
						);
					)*
					$wrap {
						$( $field, )*
					}
				}
			};
			(
				@parse struct ( $rdr:ident )
					$wrap:path | ( $newtype_type:ty | $newtype_rpt:tt )
			) => {
				$wrap(define_complex_content!(
					@parse field ($rdr) $newtype_type | $newtype_rpt
				))
			};

			// @parse enum
			(
				@parse enum ( $rdr:ident ) $ident:ident {
					$(
						$variant:ident
							$( {
								$( $field:ident: $field_type:ty | $field_rpt:tt, )*
							} )?
							$( ( $newtype_type:ty | $newtype_rpt:tt ) )?
						,
					)*
					$( 0 $empty:ident )?
				}
			) => {
				$(
					fn $variant<'b>(
						_reader: &mut _runtime::Reader<'b>,
					) -> _runtime::ParseResult<$ident> {
						Ok(
							define_complex_content!(
								@parse struct (_reader) $ident::$variant |
									$( {
										$( $field: $field_type | $field_rpt, )*
									} )?
									$( ( $newtype_type | $newtype_rpt ) )?
							)
						)
					}
				)*

				$(
					if let Ok(value) = $variant($rdr) {
						return Ok(value)
					}
				)*

				$(
					return Ok(Self::$empty);
				)?

				#[allow(dead_code)]
				return Err(concat!("no variants matched ", stringify!($ident)).into());
			};

			// @parse field
			(
				@parse field ( $rdr:ident ) $type:ty | (0usize 1usize)
			) => {
				Box::new(define_complex_content!(@parse item ($rdr) $type).ok())
			};
			(
				@parse field ( $rdr:ident ) $type:ty | (1usize 1usize)
			) => {
				Box::new(define_complex_content!(@parse item ($rdr) $type)?)
			};
			(
				@parse field ( $rdr:ident ) $type:ty | ( $min:literal $max:tt )
			) => {
				{
					let mut items = Vec::new();
					for _ in 0..$min {
						items.push(define_complex_content!(@parse item ($rdr) $type)?);
					}
					for _ in define_complex_content!(@range $min $max) {
						match define_complex_content!(@parse item ($rdr) $type) {
							Ok(value) => items.push(value),
							Err(_) => break,
						}
					}
					items
				}
			};

			// @parse item
			( @parse item ( $rdr:ident ) $type:ty ) => {
				<$type as _runtime::Parse>::parse($rdr)
			};

			// @range
			( @range $min:literal $max:literal ) => {
				$min..$max
			};
			( @range $min:literal unbounded ) => {
				$min..
			};
		}
	}
}

impl GenerateNamed for ComplexContent<'_> {
	fn generate_named(
		mut self,
		ident: Ident,
		names: &Names,
	) -> Result<TokenStream> {
		Ok(if self.sequences.len() == 1 {
			let sequence = self.sequences.pop().unwrap();
			let extends = generate_extends_impls(&sequence, &ident, names)?;
			let content = generate_sequence_definition(sequence, names, false)?;

			quote! {
				define_complex_content! {
					pub struct #ident #content
				}

				#extends
			}
		} else {
			let empty_variant = self
				.sequences
				.iter()
				.any(|sequence| is_possibly_empty(sequence))
				.then(|| quote! { 0 None });

			let mut dedup = IdentDeduplicator::new();
			let variants = self
				.sequences
				.into_iter()
				.map(|sequence| -> Result<_> {
					let name = dedup.deduplicate(identify_sequence(&sequence, names)?);
					let content = generate_sequence_definition(sequence, names, true)?;

					Ok(quote! { #name #content })
				})
				.collect::<Result<Vec<_>>>()?;

			quote! {
				define_complex_content! {
					pub enum #ident {
						#(#variants,)*
						#empty_variant
					}
				}
			}
		})
	}
}

fn identify_sequence(
	sequence: &[ComplexContentSpace],
	names: &Names,
) -> Result<Ident> {
	Ok(if sequence.len() == 1 {
		match &sequence[0] {
			ComplexContentSpace::Choice { choice, .. } => {
				names.identify_variant(choice)?
			},
			ComplexContentSpace::Group { group, .. } => {
				names.identify_variant(group)?
			},
			ComplexContentSpace::Element { element, .. } => {
				names.identify_variant(element)?
			},
			ComplexContentSpace::Any { .. } => format_ident!("Any"),
		}
	} else {
		format_ident!("Sequence")
	})
}

fn generate_sequence_definition(
	mut sequence: Vec<ComplexContentSpace>,
	names: &Names,
	prohibit_empty: bool,
) -> Result<TokenStream> {
	Ok(if sequence.len() == 1 {
		let space = sequence.pop().unwrap();
		let content =
			generate_content_space_definition(space, names, prohibit_empty)?;

		quote! { (#content) }
	} else {
		let mut dedup = IdentDeduplicator::new();
		let fields = sequence
			.into_iter()
			.map(|space| -> Result<_> {
				let name = dedup.deduplicate(identify_content_space(&space, names)?);
				let content = generate_content_space_definition(space, names, false)?;

				Ok(quote! { #name: #content })
			})
			.collect::<Result<Vec<_>>>()?;

		quote! { { #(#fields,)* } }
	})
}

fn identify_content_space(
	content_space: &ComplexContentSpace,
	names: &Names,
) -> Result<Ident> {
	Ok(match content_space {
		ComplexContentSpace::Choice { choice, .. } => {
			names.identify_name(choice)?
		},
		ComplexContentSpace::Group { group, .. } => names.identify_name(group)?,
		ComplexContentSpace::Element { element, .. } => {
			names.identify_name(element)?
		},
		ComplexContentSpace::Any { .. } => format_ident!("any"),
	})
}

fn generate_content_space_definition(
	content_space: ComplexContentSpace,
	names: &Names,
	prohibit_empty: bool,
) -> Result<TokenStream> {
	Ok(match content_space {
		ComplexContentSpace::Choice { choice, comment: _ } => {
			let name = names.identify_type(&choice)?;
			quote! {
				#name | (1usize 1usize)
			}
		},
		ComplexContentSpace::Group {
			group,
			max_occurs,
			min_occurs,
			comment: _,
		} => {
			let name = names.identify_type(&group)?;
			let occurs = generate_occurs(min_occurs, max_occurs, prohibit_empty);
			quote! {
				#name | #occurs
			}
		},
		ComplexContentSpace::Element {
			element,
			max_occurs,
			min_occurs,
		} => {
			let name = names
				.identify_type(&element)
				.unwrap_or_else(|_| quote! { _runtime::AnyElement });
			let occurs = generate_occurs(min_occurs, max_occurs, prohibit_empty);
			quote! {
				#name | #occurs
			}
		},
		ComplexContentSpace::Any {
			max_occurs,
			min_occurs,
		} => {
			let occurs = generate_occurs(min_occurs, max_occurs, prohibit_empty);
			quote! {
				_runtime::AnyElement | #occurs
			}
		},
	})
}

fn generate_occurs(
	min_occurs: MinOccurs,
	max_occurs: MaxOccurs,
	prohibit_empty: bool,
) -> TokenStream {
	let min = min_occurs.0.max(if prohibit_empty { 1 } else { 0 });
	match max_occurs {
		MaxOccurs::Fixed(max) => quote! { (#min #max) },
		MaxOccurs::Unbounded => quote! { (#min unbounded) },
	}
}

fn generate_extends_impls(
	sequence: &[ComplexContentSpace],
	ident: &Ident,
	names: &Names,
) -> Result<TokenStream> {
	let is_tuple = sequence.len() == 1;
	let mut dedup = IdentDeduplicator::new();

	sequence
		.iter()
		.map(|space| -> Result<_> {
			let field = if is_tuple {
				let index = Index::from(0);
				quote! { #index }
			} else {
				let ident = dedup.deduplicate(identify_content_space(space, names)?);
				quote! { #ident }
			};

			Ok(if let ComplexContentSpace::Choice { choice, .. } = space {
				let base = names.identify_type(choice)?;

				quote! {
					impl _runtime::Extends<#base> for #ident {
						fn into_base(self) -> #base {
							*self.#field
						}

						fn base_ref(&self) -> &#base {
							self.#field.as_ref()
						}
					}
				}
			} else {
				TokenStream::new()
			})
		})
		.collect()
}

fn is_possibly_empty(sequence: &[ComplexContentSpace]) -> bool {
	sequence.iter().all(|content_space| match content_space {
		ComplexContentSpace::Choice { .. } => false, // guess
		ComplexContentSpace::Group { min_occurs, .. }
		| ComplexContentSpace::Element { min_occurs, .. }
		| ComplexContentSpace::Any { min_occurs, .. } => min_occurs == &MinOccurs(0),
	})
}

impl Identify for ComplexContent<'_> {
	fn identify_name(&self) -> Result<Ident> {
		Ok(format_ident!("value"))
	}

	fn identify_type(&self) -> Result<Ident> {
		Ok(format_ident!("Type"))
	}
}
