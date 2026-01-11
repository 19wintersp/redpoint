use diesel::pg::Pg;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use tracing::instrument;

use crate::Connection;
use crate::model::Timestamp;
use crate::schema::metar;

#[derive(Clone, Debug, PartialEq, Identifiable, Queryable, Selectable)]
#[diesel(table_name = metar, primary_key(station), check_for_backend(Pg))]
pub struct Metar {
	pub station: String,
	pub raw: String,
	pub observed: Option<Timestamp>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = metar, check_for_backend(Pg))]
pub struct NewMetar<'a> {
	pub station: &'a str,
	pub raw: &'a str,
	pub observed: Option<Timestamp>,
}

impl NewMetar<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Metar> {
		diesel::insert_into(metar::table)
			.values(self)
			.returning(Metar::as_returning())
			.get_result(&mut conn)
			.await
	}
}
