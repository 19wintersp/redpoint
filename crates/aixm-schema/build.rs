use std::ffi::OsStr;
use std::path::Path;

mod ns {
	pub static AIXM: &[u8] = b"http://www.aixm.aero/schema/5.1";
	pub static MESSAGE: &[u8] = b"http://www.aixm.aero/schema/5.1/message";
	pub static GML: &[u8] = b"http://www.opengis.net/gml/3.2";
	pub static XLINK: &[u8] = b"http://www.w3.org/1999/xlink";
}

static NAMESPACES: &[(&[u8], &str)] = &[
	(ns::AIXM, "aixm::v5_1"),
	(ns::MESSAGE, "aixm::v5_1::message"),
	(ns::GML, "gml::v3_2"),
	(ns::XLINK, "xlink"),
];

static EXCLUDE_ATTRS: &[(&[u8], &[u8])] = &[
	(ns::AIXM, b"nilReason"),
	(ns::GML, b"OwnershipAttributeGroup"),
];

static SCHEMA_DIR: &str = "schema/";
static OUTPUT_FILE: &str = "schema.rs";

fn main() {
	println!("cargo::rerun-if-changed={SCHEMA_DIR}");

	let mut sources = Vec::new();
	find_sources(Path::new(SCHEMA_DIR), &mut sources).unwrap();

	let schema =
		redpoint_xsd_build::build(&sources, NAMESPACES, EXCLUDE_ATTRS).unwrap();

	let mut output_path = std::env::var("OUT_DIR").unwrap();
	output_path.push('/');
	output_path.push_str(OUTPUT_FILE);

	std::fs::write(&output_path, &schema).unwrap();
}

fn find_sources(path: &Path, sources: &mut Vec<String>) -> std::io::Result<()> {
	for entry in std::fs::read_dir(path)? {
		let entry = entry?;
		let path = entry.path();

		if entry.file_type()?.is_dir() {
			find_sources(&path, sources)?;
		} else if path.extension() == Some(OsStr::new("xsd")) {
			let source = std::fs::read_to_string(&path)?;
			sources.push(source);
		} else {
			println!("cargo::warning=skipping non-xsd file {path:?}");
		}
	}

	Ok(())
}
