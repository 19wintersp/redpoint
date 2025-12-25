use crate::Connection;
use crate::model::{NotamSource, Timestamp};
use crate::schema::notam;

use diesel::pg::Pg;
use diesel::prelude::*;

use diesel_async::RunQueryDsl;

use postgis_diesel::types::Point;

use tracing::instrument;

use uuid::Uuid;

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = notam,
	belongs_to(NotamSource, foreign_key = source),
	primary_key(issuer, number),
	check_for_backend(Pg),
)]
pub struct Notam {
	pub issuer: String,
	pub number: String,
	pub start_time: Option<Timestamp>,
	pub end_time: Option<Timestamp>,
	pub locations: String,
	pub centre: Point,
	pub radius: i16,
	pub formatted: String,
	pub source: Uuid,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = notam, check_for_backend(Pg))]
pub struct NewNotam<'a> {
	pub issuer: Option<&'a str>,
	pub number: &'a str,
	pub start_time: Option<Timestamp>,
	pub end_time: Option<Timestamp>,
	pub locations: &'a str,
	pub centre: Point,
	pub radius: i16,
	pub formatted: &'a str,
	pub source: Uuid,
}

impl NewNotam<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Notam> {
		diesel::insert_into(notam::table)
			.values(self)
			.returning(Notam::as_returning())
			.get_result(&mut conn)
			.await
	}
}
