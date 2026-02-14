use crate::Connection;
use crate::model::{Distance, Source};
use crate::schema::{navaid, navaidsystem, navaidsystemcomponent, sql_types};

use diesel::deserialize::FromSqlRow;
use diesel::expression::AsExpression;
use diesel::pg::Pg;
use diesel::prelude::*;

use diesel_async::RunQueryDsl;

use diesel_derive_composite::Composite;

use postgis_diesel::types::Point;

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
#[diesel(sql_type = sql_types::Navaidtype)]
#[cfg_attr(
	feature = "typescript",
	derive(serde::Serialize, ts_rs::TS),
	serde(rename_all = "kebab-case"),
	ts(export, export_to = "db.d.ts")
)]
pub enum NavaidType {
	Dme,
	Glidepath,
	Localiser,
	Marker,
	Ndb,
	Tacan,
	Vor,
	Other,
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = navaidsystem,
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct NavaidSystem {
	pub id: Uuid,
	pub designator: String,
	pub name: Option<String>,
	pub location: Option<Point>,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = navaidsystem, check_for_backend(Pg))]
pub struct NewNavaidSystem<'a> {
	pub id: Option<Uuid>,
	pub designator: &'a str,
	pub name: Option<&'a str>,
	pub location: Option<Point>,
	pub source: Option<Uuid>,
}

impl NewNavaidSystem<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(
		&self,
		mut conn: &Connection,
	) -> QueryResult<NavaidSystem> {
		diesel::insert_into(navaidsystem::table)
			.values(self)
			.returning(NavaidSystem::as_returning())
			.get_result(&mut conn)
			.await
	}
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = navaid,
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct Navaid {
	pub id: Uuid,
	#[diesel(column_name = "type_")]
	pub kind: NavaidType,
	pub channel: Option<String>,
	pub angle: Option<f32>,
	pub distance: Option<Distance>,
	pub location: Point,
	pub designator: Option<String>,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = navaid, check_for_backend(Pg))]
pub struct NewNavaid<'a> {
	pub id: Option<Uuid>,
	#[diesel(column_name = "type_")]
	pub kind: NavaidType,
	pub channel: Option<&'a str>,
	pub angle: Option<f32>,
	pub distance: Option<Distance>,
	pub location: Point,
	pub designator: Option<&'a str>,
	pub source: Option<Uuid>,
}

impl NewNavaid<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Navaid> {
		diesel::insert_into(navaid::table)
			.values(self)
			.returning(Navaid::as_returning())
			.get_result(&mut conn)
			.await
	}
}

#[derive(
	Clone,
	Copy,
	Debug,
	PartialEq,
	Identifiable,
	Queryable,
	Selectable,
	Associations,
	Insertable,
)]
#[diesel(
	table_name = navaidsystemcomponent,
	belongs_to(NavaidSystem, foreign_key = system),
	belongs_to(Navaid, foreign_key = navaid),
	primary_key(system, navaid),
	check_for_backend(Pg),
)]
pub struct NavaidSystemComponent {
	pub system: Uuid,
	pub navaid: Uuid,
}

impl NavaidSystemComponent {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Self> {
		diesel::insert_into(navaidsystemcomponent::table)
			.values(self)
			.returning(Self::as_returning())
			.get_result(&mut conn)
			.await
	}
}
