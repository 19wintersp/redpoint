//! Code generation based on the output from the processing stage.
//!
//! This module takes the output from the `process` module and converts its type
//! definitions into Rust structures and XML parsers.

mod attribute;
mod attribute_group;
mod complex_content;
mod complex_type;
mod content_group;
mod element;
mod schema;
mod simple_content;
mod substitution;

use std::collections::{BTreeMap, HashMap, HashSet};

use anyhow::{Result, anyhow, bail};
use proc_macro2::{Ident, TokenStream};
use quick_xml::name::{LocalName, Namespace};
use quote::{ToTokens, format_ident, quote};

use crate::process::*;

static RUNTIME_CRATE: &str = "redpoint_xsd";

pub fn generate(
	schemas: Vec<Schema>,
	namespaces: HashMap<Namespace, &str>,
) -> Result<String> {
	let mut module_tree = Module::default();

	for schema in schemas {
		if let Some(path) = namespaces.get(&schema.namespace) {
			module_tree.insert(path, schema);
		} else {
			bail!("unknown namespace {:?}", &schema.namespace)
		}
	}

	let names = Names {
		namespaces: &namespaces,
		child_module: None,
		child_names: Vec::new(),
		child_types: Vec::new(),
	};

	let module = module_tree.generate_named(format_ident!("all"), &names)?;
	let macros = vec![
		attribute_group::macros(),
		complex_content::macros(),
		complex_type::macros(),
		simple_content::macros(),
		substitution::macros(),
	];

	let code = quote! {
		use all as _root;

		#( #macros )*

		#[allow(non_camel_case_types, non_snake_case, unused)]
		#module
	};

	let parsed = syn::parse2(code)?;
	Ok(prettyplease::unparse(&parsed))
}

#[derive(Default)]
struct Module<'a> {
	modules: BTreeMap<String, Module<'a>>,
	schemas: Vec<Schema<'a>>,
}

impl<'a> Module<'a> {
	fn insert(&mut self, path: &str, schema: Schema<'a>) {
		if path.is_empty() {
			self.schemas.push(schema);
		} else {
			let (prefix, path) = path.split_once("::").unwrap_or((path, ""));
			self
				.modules
				.entry(prefix.into())
				.or_default()
				.insert(path, schema);
		}
	}
}

struct Names<'a> {
	namespaces: &'a HashMap<Namespace<'a>, &'a str>,
	child_module: Option<Ident>,
	child_names: Vec<Ident>,
	child_types: Vec<Ident>,
}

impl Names<'_> {
	fn identify_name(&self, name: &Name) -> Result<Ident> {
		let ident = match name {
			Name::Primitive(primitive) => match primitive {
				Primitive::Unit => format_ident!("none"),
				Primitive::Boolean => format_ident!("boolean"),
				Primitive::UnsignedInteger => format_ident!("unsigned"),
				Primitive::SignedInteger => format_ident!("signed"),
				Primitive::Float => format_ident!("float"),
				Primitive::String => format_ident!("string"),
			},
			Name::Global(_, local) => local.identify_name()?,
			Name::Child(i) => self.child_names[*i].clone(),
		};

		// special case to handle this identifier
		Ok(if ident == format_ident!("type") {
			format_ident!("_type")
		} else {
			ident
		})
	}

	fn identify_type(&self, name: &Name) -> Result<TokenStream> {
		Ok(match name {
			Name::Primitive(primitive) => match primitive {
				Primitive::Unit => quote! { () },
				Primitive::Boolean => quote! { bool },
				Primitive::UnsignedInteger => quote! { usize },
				Primitive::SignedInteger => quote! { isize },
				Primitive::Float => quote! { f64 },
				Primitive::String => quote! { String },
			},
			Name::Global(namespace, local) => {
				let ident = identify_global(local);
				let path = self
					.namespaces
					.get(namespace)
					.ok_or_else(|| anyhow!("unknown namespace {namespace:?}"))?
					.parse::<TokenStream>()
					.map_err(|err| anyhow!("invalid path: {err}"))?;

				quote! {
					_root::#path::#ident
				}
			},
			Name::Child(i) => {
				let ident = &self.child_types[*i];
				if let Some(child_module) = &self.child_module {
					quote! {
						#child_module::#ident
					}
				} else {
					quote! {
						#ident
					}
				}
			},
		})
	}

	fn identify_variant(&self, name: &Name) -> Result<Ident> {
		Ok(match name {
			Name::Primitive(primitive) => match primitive {
				Primitive::Unit => format_ident!("None"),
				Primitive::Boolean => format_ident!("Boolean"),
				Primitive::UnsignedInteger => format_ident!("Unsigned"),
				Primitive::SignedInteger => format_ident!("Signed"),
				Primitive::Float => format_ident!("Float"),
				Primitive::String => format_ident!("String"),
			},
			Name::Global(_, local) => local.identify_type()?,
			Name::Child(i) => self.child_types[*i].clone(),
		})
	}
}

struct IdentDeduplicator(HashSet<String>);

impl IdentDeduplicator {
	fn new() -> Self {
		Self(HashSet::new())
	}

	fn deduplicate(&mut self, ident: Ident) -> Ident {
		let string = ident.to_string();
		let ends_with_digit = string.ends_with(|c: char| c.is_ascii_digit());
		let separator = if ends_with_digit { "_" } else { "" };

		if self.0.insert(string) {
			return ident
		}

		for i in 2..1000 {
			let candidate = format!("{ident}{separator}{i}");
			if self.0.insert(candidate.clone()) {
				return format_ident!("{candidate}")
			}
		}

		unreachable!()
	}
}

trait Generate {
	fn generate(self, names: &Names) -> Result<TokenStream>;
}

impl<T: GenerateNamed + Identify> Generate for T {
	fn generate(self, names: &Names) -> Result<TokenStream> {
		let ident = self.identify_type()?;
		self.generate_named(ident, names)
	}
}

trait GenerateNamed: Sized {
	fn generate_named(self, ident: Ident, names: &Names) -> Result<TokenStream>;
}

impl GenerateNamed for Module<'_> {
	fn generate_named(self, ident: Ident, names: &Names) -> Result<TokenStream> {
		let runtime_crate = format_ident!("{RUNTIME_CRATE}");
		let mut stream = quote! {
			extern crate #runtime_crate as _runtime;

			mod _root {
				pub use super::super::_root::*;
			}
		};

		for (ident, module) in self.modules {
			let ident = ident.as_str().identify_name()?;
			module.generate_named(ident, names)?.to_tokens(&mut stream);
		}

		for schema in self.schemas {
			schema.generate(names)?.to_tokens(&mut stream);
		}

		Ok(quote! {
			pub mod #ident {
				#stream
			}
		})
	}
}

trait Identify {
	fn identify_name(&self) -> Result<Ident>;
	fn identify_type(&self) -> Result<Ident>;
}

impl Identify for str {
	fn identify_name(&self) -> Result<Ident> {
		let name = heck::AsSnakeCase(self);
		Ok(format_ident!("{name}"))
	}

	fn identify_type(&self) -> Result<Ident> {
		let name = heck::AsPascalCase(self);
		Ok(format_ident!("{name}"))
	}
}

impl<T: AsRef<[u8]>> Identify for T {
	fn identify_name(&self) -> Result<Ident> {
		let name = heck::AsSnakeCase(std::str::from_utf8(self.as_ref())?);
		Ok(format_ident!("{name}"))
	}

	fn identify_type(&self) -> Result<Ident> {
		let name = heck::AsPascalCase(std::str::from_utf8(self.as_ref())?);
		Ok(format_ident!("{name}"))
	}
}

// special case required due to lowercased names
fn identify_global(name: &LocalName) -> Ident {
	let ident = name.identify_type().unwrap(); // infallible
	if (name.as_ref()[0] as char).is_ascii_lowercase() {
		format_ident!("_{ident}")
	} else {
		ident
	}
}
