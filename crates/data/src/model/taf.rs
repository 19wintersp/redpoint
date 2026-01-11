use diesel::pg::Pg;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use tracing::instrument;

use crate::Connection;
use crate::model::Timestamp;
use crate::schema::taf;

#[derive(Clone, Debug, PartialEq, Identifiable, Queryable, Selectable)]
#[diesel(table_name = taf, primary_key(station), check_for_backend(Pg))]
pub struct Taf {
	pub station: String,
	pub raw: String,
	pub issued: Option<Timestamp>,
	pub valid_from: Option<Timestamp>,
	pub valid_to: Option<Timestamp>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = taf, check_for_backend(Pg))]
pub struct NewTaf<'a> {
	pub station: &'a str,
	pub raw: &'a str,
	pub issued: Option<Timestamp>,
	pub valid_from: Option<Timestamp>,
	pub valid_to: Option<Timestamp>,
}

impl NewTaf<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Taf> {
		diesel::insert_into(taf::table)
			.values(self)
			.returning(Taf::as_returning())
			.get_result(&mut conn)
			.await
	}
}
