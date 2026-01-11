use std::fmt::{self, Formatter};
use std::str::FromStr;

use redpoint_data::model::Timestamp as DbTimestamp;
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use time::UtcDateTime;
use time::error::Parse as ParseError;
use time::format_description::well_known::Rfc3339;

#[derive(Clone, Copy)]
pub struct Timestamp(DbTimestamp);

impl From<i64> for Timestamp {
	fn from(from: i64) -> Self {
		Self(DbTimestamp::from_unix(from))
	}
}

impl From<Timestamp> for DbTimestamp {
	fn from(from: Timestamp) -> Self {
		from.0
	}
}

impl FromStr for Timestamp {
	type Err = ParseError;

	fn from_str(s: &str) -> Result<Self, ParseError> {
		UtcDateTime::parse(s, &Rfc3339)
			.map(|timestamp| timestamp.unix_timestamp().into())
	}
}

impl<'de> Deserialize<'de> for Timestamp {
	fn deserialize<D>(de: D) -> Result<Self, D::Error>
	where
		D: Deserializer<'de>,
	{
		de.deserialize_any(TimestampVisitor)
	}
}

struct TimestampVisitor;

impl<'de> Visitor<'de> for TimestampVisitor {
	type Value = Timestamp;

	fn expecting(&self, formatter: &mut Formatter) -> fmt::Result {
		write!(formatter, "a date-time string or timestamp")
	}

	fn visit_str<E>(self, s: &str) -> Result<Timestamp, E>
	where
		E: Error,
	{
		Timestamp::from_str(s).map_err(E::custom)
	}

	fn visit_i64<E>(self, v: i64) -> Result<Timestamp, E>
	where
		E: Error,
	{
		Ok(v.into())
	}

	fn visit_u64<E>(self, v: u64) -> Result<Timestamp, E>
	where
		E: Error,
	{
		self.visit_i64(v as i64)
	}

	fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
	where
		A: MapAccess<'de>,
	{
		if let Some(("$text", value)) = map.next_entry()? {
			let value = self.visit_str(value)?;
			if map.next_key::<String>()?.is_some() {
				Err(A::Error::custom("expected end of map"))
			} else {
				Ok(value)
			}
		} else {
			Err(A::Error::custom("unknown map key"))
		}
	}
}
