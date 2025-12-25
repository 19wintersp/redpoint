use crate::Connection;
use crate::model::Source;
use crate::schema::fir;

use diesel::pg::Pg;
use diesel::prelude::*;

use diesel_async::RunQueryDsl;

use postgis_diesel::types::{MultiPolygon, Point};

use tracing::instrument;

use uuid::Uuid;

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = fir,
	belongs_to(Source, foreign_key = source),
	primary_key(designator),
	check_for_backend(Pg),
)]
pub struct Fir {
	pub designator: String,
	pub name: String,
	pub area: MultiPolygon<Point>,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = fir, check_for_backend(Pg))]
pub struct NewFir<'a> {
	pub designator: &'a str,
	pub name: &'a str,
	pub area: &'a MultiPolygon<Point>,
	pub source: Option<Uuid>,
}

impl NewFir<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Fir> {
		diesel::insert_into(fir::table)
			.values(self)
			.returning(Fir::as_returning())
			.get_result(&mut conn)
			.await
	}
}
