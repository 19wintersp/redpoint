use crate::Connection;
use crate::model::{Aerodrome, NavaidSystem, Runway, Source};
use crate::schema::instrumentpoint;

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
	table_name = instrumentpoint,
	belongs_to(Aerodrome, foreign_key = aerodrome),
	belongs_to(Runway, foreign_key = threshold),
	belongs_to(NavaidSystem, foreign_key = navaid),
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct InstrumentPoint {
	pub id: Uuid,
	pub designator: String,
	pub designated: bool,
	pub aerodrome: Option<Uuid>,
	pub threshold: Option<Uuid>,
	pub navaid: Option<Uuid>,
	pub location: Point,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = instrumentpoint, check_for_backend(Pg))]
pub struct NewInstrumentPoint<'a> {
	pub id: Option<Uuid>,
	pub designator: &'a str,
	pub designated: bool,
	pub aerodrome: Option<Uuid>,
	pub threshold: Option<Uuid>,
	pub navaid: Option<Uuid>,
	pub location: Point,
	pub source: Option<Uuid>,
}

impl NewInstrumentPoint<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(
		&self,
		mut conn: &Connection,
	) -> QueryResult<InstrumentPoint> {
		diesel::insert_into(instrumentpoint::table)
			.values(self)
			.returning(InstrumentPoint::as_returning())
			.get_result(&mut conn)
			.await
	}
}
