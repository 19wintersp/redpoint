use crate::Connection;
use crate::model::{Altitude, MilitaryStatus, Source};
use crate::schema::{airspace, sql_types};

use diesel::deserialize::FromSqlRow;
use diesel::expression::AsExpression;
use diesel::pg::Pg;
use diesel::prelude::*;

use diesel_async::RunQueryDsl;

use diesel_derive_composite::Composite;

use postgis_diesel::types::{Point, Polygon};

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
#[diesel(sql_type = sql_types::Airspacetype)]
#[cfg_attr(
	feature = "typescript",
	derive(serde::Serialize, ts_rs::TS),
	serde(rename_all = "kebab-case"),
	ts(export, export_to = "db.d.ts")
)]
pub enum AirspaceType {
	Fir,
	Uir,
	Cta,
	Oca,
	Uta,
	Tma,
	Ctr,
	Ota,
	Sector,
	Tsa,
	Cba,
	Rca,
	Prohibited,
	Restricted,
	Danger,
	Adiz,
	Dangerous,
	Asr,
	Atz,
	Aiaa,
	Fbz,
	Fra,
	Frz,
	Lfz,
	Npz,
	Osa,
	Refuelling,
	Rmz,
	Rpz,
	Tmz,
	Tra,
	TraG,
	Other,
}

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
#[diesel(sql_type = sql_types::Airspaceclass)]
#[cfg_attr(
	feature = "typescript",
	derive(serde::Serialize, ts_rs::TS),
	serde(rename_all = "kebab-case"),
	ts(export, export_to = "db.d.ts")
)]
pub enum AirspaceClass {
	A,
	B,
	C,
	D,
	E,
	F,
	G,
	Other,
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = airspace,
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct Airspace {
	pub id: Uuid,
	#[diesel(column_name = "type_")]
	pub kind: AirspaceType,
	pub designator: Option<String>,
	pub name: Option<String>,
	pub military: Option<MilitaryStatus>,
	pub upper_limit: Option<Altitude>,
	pub lower_limit: Option<Altitude>,
	pub maximum_limit: Option<Altitude>,
	pub minimum_limit: Option<Altitude>,
	pub conditional: Option<bool>,
	pub class: Option<AirspaceClass>,
	pub area: Polygon<Point>,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = airspace, check_for_backend(Pg))]
pub struct NewAirspace<'a> {
	pub id: Option<Uuid>,
	#[diesel(column_name = "type_")]
	pub kind: AirspaceType,
	pub designator: Option<&'a str>,
	pub name: Option<&'a str>,
	pub military: Option<MilitaryStatus>,
	pub upper_limit: Option<Altitude>,
	pub lower_limit: Option<Altitude>,
	pub maximum_limit: Option<Altitude>,
	pub minimum_limit: Option<Altitude>,
	pub conditional: Option<bool>,
	pub class: Option<AirspaceClass>,
	pub area: &'a Polygon<Point>,
	pub source: Option<Uuid>,
}

impl NewAirspace<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Airspace> {
		diesel::insert_into(airspace::table)
			.values(self)
			.returning(Airspace::as_returning())
			.get_result(&mut conn)
			.await
	}
}
