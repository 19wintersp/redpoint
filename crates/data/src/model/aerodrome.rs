use diesel::deserialize::FromSqlRow;
use diesel::expression::AsExpression;
use diesel::pg::Pg;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use diesel_derive_composite::Composite;
use postgis_diesel::types::{LineString, Point};
use tracing::instrument;
use uuid::Uuid;

use crate::Connection;
use crate::model::{Distance, MilitaryStatus, Source};
use crate::schema::{aerodrome, runway, sql_types};

#[derive(
	Clone,
	Copy,
	Debug,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	Composite,
	FromSqlRow,
	AsExpression,
)]
#[diesel(sql_type = sql_types::Aerodrometype)]
#[cfg_attr(
	feature = "typescript",
	derive(serde::Serialize, ts_rs::TS),
	serde(rename_all = "kebab-case"),
	ts(export, export_to = "db.d.ts")
)]
pub enum AerodromeType {
	Ad,
	Ah,
	Hp,
	Ls,
	Other,
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = aerodrome,
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct Aerodrome {
	pub id: Uuid,
	pub icao: Option<String>,
	pub iata: Option<String>,
	pub name: Option<String>,
	#[diesel(column_name = "type_")]
	pub kind: AerodromeType,
	pub private: Option<bool>,
	pub military: Option<MilitaryStatus>,
	pub elevation: Option<Distance>,
	pub abandoned: Option<bool>,
	pub arp: Point,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = aerodrome, check_for_backend(Pg))]
pub struct NewAerodrome<'a> {
	pub id: Option<Uuid>,
	pub icao: Option<&'a str>,
	pub iata: Option<&'a str>,
	pub name: Option<&'a str>,
	#[diesel(column_name = "type_")]
	pub kind: AerodromeType,
	pub private: Option<bool>,
	pub military: Option<MilitaryStatus>,
	pub elevation: Option<Distance>,
	pub abandoned: Option<bool>,
	pub arp: Point,
	pub source: Option<Uuid>,
}

impl NewAerodrome<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Aerodrome> {
		diesel::insert_into(aerodrome::table)
			.values(self)
			.returning(Aerodrome::as_returning())
			.get_result(&mut conn)
			.await
	}
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = runway,
	belongs_to(Aerodrome, foreign_key = aerodrome),
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct Runway {
	pub id: Uuid,
	pub aerodrome: Option<Uuid>,
	pub designator: String,
	pub bearing: Option<f32>,
	pub length: Option<Distance>,
	pub width: Option<Distance>,
	pub centreline: LineString<Point>,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = runway, check_for_backend(Pg))]
pub struct NewRunway<'a> {
	pub id: Option<Uuid>,
	pub aerodrome: Option<Uuid>,
	pub designator: &'a str,
	pub bearing: Option<f32>,
	pub length: Option<Distance>,
	pub width: Option<Distance>,
	pub centreline: &'a LineString<Point>,
	pub source: Option<Uuid>,
}

impl NewRunway<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Runway> {
		diesel::insert_into(runway::table)
			.values(self)
			.returning(Runway::as_returning())
			.get_result(&mut conn)
			.await
	}
}
