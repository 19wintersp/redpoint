use crate::Connection;
use crate::model::{Altitude, MilitaryStatus, Source};
use crate::schema::{route, routesegment, sql_types};

use diesel::deserialize::FromSqlRow;
use diesel::expression::AsExpression;
use diesel::pg::Pg;
use diesel::prelude::*;

use diesel_async::RunQueryDsl;

use diesel_derive_composite::Composite;

use postgis_diesel::types::{LineString, Point};

use tracing::instrument;

use uuid::Uuid;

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
#[diesel(sql_type = sql_types::Routetype)]
#[cfg_attr(
	feature = "typescript",
	derive(serde::Serialize, ts_rs::TS),
	serde(rename_all = "kebab-case"),
	ts(export, export_to = "db.d.ts")
)]
pub enum RouteType {
	Ats,
	Nat,
	Other,
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = route,
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct Route {
	pub id: Uuid,
	#[diesel(column_name = "type_")]
	pub kind: RouteType,
	pub designator: String,
	pub military: Option<MilitaryStatus>,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = route, check_for_backend(Pg))]
pub struct NewRoute<'a> {
	pub id: Option<Uuid>,
	#[diesel(column_name = "type_")]
	pub kind: RouteType,
	pub designator: &'a str,
	pub military: Option<MilitaryStatus>,
	pub source: Option<Uuid>,
}

impl NewRoute<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Route> {
		diesel::insert_into(route::table)
			.values(self)
			.returning(Route::as_returning())
			.get_result(&mut conn)
			.await
	}
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = routesegment,
	belongs_to(Route, foreign_key = route),
	check_for_backend(Pg),
)]
pub struct RouteSegment {
	pub id: Uuid,
	pub route: Uuid,
	pub upper_limit: Option<Altitude>,
	pub lower_limit: Option<Altitude>,
	pub rnp: Option<f32>,
	pub conditional: Option<bool>,
	pub start_point: Uuid,
	pub end_point: Uuid,
	pub report_start: Option<bool>,
	pub report_end: Option<bool>,
	pub unidirectional: Option<bool>,
	pub centreline: LineString<Point>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = routesegment, check_for_backend(Pg))]
pub struct NewRouteSegment<'a> {
	pub id: Option<Uuid>,
	pub route: Uuid,
	pub upper_limit: Option<Altitude>,
	pub lower_limit: Option<Altitude>,
	pub rnp: Option<f32>,
	pub conditional: Option<bool>,
	pub start_point: Uuid,
	pub end_point: Uuid,
	pub report_start: Option<bool>,
	pub report_end: Option<bool>,
	pub unidirectional: Option<bool>,
	pub centreline: &'a LineString<Point>,
}

impl NewRouteSegment<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(
		&self,
		mut conn: &Connection,
	) -> QueryResult<RouteSegment> {
		diesel::insert_into(routesegment::table)
			.values(self)
			.returning(RouteSegment::as_returning())
			.get_result(&mut conn)
			.await
	}
}
