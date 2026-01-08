use anyhow::Result;
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};

use super::{GenerateNamed, Identify, Names};
use crate::process::*;

impl GenerateNamed for ContentGroup<'_> {
	fn generate_named(self, ident: Ident, names: &Names) -> Result<TokenStream> {
		let inner = names.identify_type(&self.content)?;

		let comment = self.comment.map(|comment| quote! { #[doc = #comment] });

		Ok(quote! {
			#comment
			pub type #ident = #inner;
		})
	}
}

impl Identify for ContentGroup<'_> {
	fn identify_name(&self) -> Result<Ident> {
		Ok(format_ident!("group"))
	}

	fn identify_type(&self) -> Result<Ident> {
		Ok(format_ident!("Group"))
	}
}
