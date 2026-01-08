mod schema {
	include!(concat!(env!("OUT_DIR"), "/schema.rs"));
}

pub use redpoint_xsd::parse;
pub use schema::all::*;
