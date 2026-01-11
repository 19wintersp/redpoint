use diesel::pg::Pg;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use postgis_diesel::types::{GeometryContainer, Point};
use tracing::instrument;

use crate::Connection;
use crate::model::Timestamp;
use crate::schema::sigmet;

#[derive(Clone, Debug, PartialEq, Identifiable, Queryable, Selectable)]
#[diesel(table_name = sigmet, primary_key(fir, series), check_for_backend(Pg))]
pub struct Sigmet {
	pub fir: String,
	pub series: String,
	pub raw: String,
	pub hazard: String,
	pub geometry: GeometryContainer<Point>,
	pub valid_from: Option<Timestamp>,
	pub valid_to: Option<Timestamp>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = sigmet, check_for_backend(Pg))]
pub struct NewSigmet<'a> {
	pub fir: &'a str,
	pub series: &'a str,
	pub raw: &'a str,
	pub hazard: &'a str,
	pub geometry: &'a GeometryContainer<Point>,
	pub valid_from: Option<Timestamp>,
	pub valid_to: Option<Timestamp>,
}

impl NewSigmet<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Sigmet> {
		diesel::insert_into(sigmet::table)
			.values(self)
			.returning(Sigmet::as_returning())
			.get_result(&mut conn)
			.await
	}
}
