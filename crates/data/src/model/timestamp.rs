use std::time::{Duration, SystemTime};

use diesel::data_types::PgTimestamp;
use diesel::deserialize::{self, FromSql, FromSqlRow};
use diesel::expression::AsExpression;
use diesel::pg::{Pg, PgValue};
use diesel::serialize::{self, Output, ToSql};
use diesel::sql_types;

#[derive(
	Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, AsExpression, FromSqlRow,
)]
#[diesel(sql_type = sql_types::Timestamp)]
pub struct Timestamp(pub PgTimestamp);

// 30 years: difference between Unix and Postgres epochs
const EPOCH_DELTA: Duration = Duration::from_secs(946_684_800);
// milliseconds per second
const UNIT_FACTOR: i64 = 1_000_000;

impl Timestamp {
	pub fn now() -> Self {
		Self(PgTimestamp(
			SystemTime::now()
				.duration_since(SystemTime::UNIX_EPOCH + EPOCH_DELTA)
				.map(|duration| {
					duration.as_secs() as i64 * UNIT_FACTOR
						+ duration.subsec_micros() as i64
				})
				// system clock is before epoch (and is thus wrong!); return default
				.unwrap_or(0),
		))
	}

	pub fn from_unix(timestamp: i64) -> Self {
		Self(PgTimestamp(
			(timestamp - EPOCH_DELTA.as_secs() as i64) * UNIT_FACTOR,
		))
	}

	pub fn to_unix(self) -> i64 {
		self.0.0 / UNIT_FACTOR + EPOCH_DELTA.as_secs() as i64
	}
}

impl ToSql<sql_types::Timestamp, Pg> for Timestamp {
	fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
		<PgTimestamp as ToSql<sql_types::Timestamp, _>>::to_sql(&self.0, out)
	}
}

impl FromSql<sql_types::Timestamp, Pg> for Timestamp {
	fn from_sql(bytes: PgValue<'_>) -> deserialize::Result<Self> {
		<PgTimestamp as FromSql<sql_types::Timestamp, _>>::from_sql(bytes).map(Self)
	}
}
