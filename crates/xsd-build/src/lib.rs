mod generate;
mod parse;
mod process;

use std::collections::{HashMap, HashSet};

use anyhow::{Result, anyhow};
use quick_xml::name::{Namespace, QName};

pub fn build(
	sources: &[impl AsRef<str>],
	namespaces: &[(&[u8], &str)],
	exclude_attrs: &[(&[u8], &[u8])],
) -> Result<String> {
	let schemas = sources
		.into_iter()
		.map(|source| parse::parse(source.as_ref()))
		.collect::<Result<Vec<_>, _>>()
		.map_err(|err| anyhow!("+{}: {}", err.offset, err.error))?;

	let exclude_attrs =
		HashSet::from_iter(exclude_attrs.into_iter().map(|(namespace, local)| {
			(Namespace(namespace), QName(local).local_name())
		}));
	let schemas = process::process(schemas.iter().collect(), exclude_attrs)?;

	let namespaces = HashMap::from_iter(
		namespaces
			.into_iter()
			.map(|(namespace, path)| (Namespace(namespace), *path)),
	);
	generate::generate(schemas, namespaces)
}
