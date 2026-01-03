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

impl InstrumentPoint {
	async fn by_id(id: Uuid, mut conn: &Connection) -> QueryResult<Option<Self>> {
		instrumentpoint::table
			.filter(instrumentpoint::id.eq(id))
			.get_result(&mut conn)
			.await
			.optional()
	}

	#[instrument(skip(conn))]
	pub async fn upsert_aerodrome(
		id: Uuid,
		mut conn: &Connection,
	) -> QueryResult<Self> {
		match Self::by_id(id, &mut conn).await? {
			Some(row) => Ok(row),
			None => {
				use crate::schema::aerodrome;

				let (icao, location, source) = aerodrome::table
					.select((aerodrome::icao, aerodrome::arp, aerodrome::source))
					.filter(aerodrome::id.eq(id))
					.filter(aerodrome::icao.is_not_null())
					.get_result::<(Option<String>, Point, Option<Uuid>)>(&mut conn)
					.await?;

				NewInstrumentPoint {
					id: Some(id),
					designator: &icao.unwrap(),
					designated: true,
					aerodrome: Some(id),
					threshold: None,
					navaid: None,
					location,
					source,
				}
				.insert(conn)
				.await
			},
		}
	}

	#[instrument(skip(conn))]
	pub async fn upsert_threshold(
		id: Uuid,
		mut conn: &Connection,
	) -> QueryResult<Self> {
		match Self::by_id(id, &mut conn).await? {
			Some(row) => Ok(row),
			None => {
				use crate::schema::runway;

				mod st {
					use diesel::sql_types::Integer;
					use postgis_diesel::sql_types::Geometry;

					#[diesel::declare_sql_function]
					extern "SQL" {
						#[sql_name = "ST_PointN"]
						fn point_n(geometry: Geometry, n: Integer) -> Geometry;
					}
				}

				let (designator, location, source) = runway::table
					.select((
						runway::designator,
						st::point_n(runway::centreline, 0),
						runway::source,
					))
					.filter(runway::id.eq(id))
					.get_result::<(String, Point, Option<Uuid>)>(&mut conn)
					.await?;

				NewInstrumentPoint {
					id: Some(id),
					designator: &designator,
					designated: false,
					aerodrome: None,
					threshold: Some(id),
					navaid: None,
					location,
					source,
				}
				.insert(conn)
				.await
			},
		}
	}

	#[instrument(skip(conn))]
	pub async fn upsert_navaid(
		id: Uuid,
		mut conn: &Connection,
	) -> QueryResult<Self> {
		match Self::by_id(id, &mut conn).await? {
			Some(row) => Ok(row),
			None => {
				use crate::schema::navaidsystem;

				let (designator, location, source) = navaidsystem::table
					.select((
						navaidsystem::designator,
						navaidsystem::location,
						navaidsystem::source,
					))
					.filter(navaidsystem::id.eq(id))
					.filter(navaidsystem::location.is_not_null())
					.get_result::<(String, Option<Point>, Option<Uuid>)>(&mut conn)
					.await?;

				NewInstrumentPoint {
					id: Some(id),
					designator: &designator,
					designated: true,
					aerodrome: None,
					threshold: None,
					navaid: Some(id),
					location: location.unwrap(),
					source,
				}
				.insert(conn)
				.await
			},
		}
	}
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
