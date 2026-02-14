use crate::Connection;
use crate::model::Source;
use crate::schema::{sql_types, visualpoint};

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
#[diesel(sql_type = sql_types::Visualpointtype)]
#[cfg_attr(
	feature = "typescript",
	derive(serde::Serialize, ts_rs::TS),
	serde(rename_all = "kebab-case"),
	ts(export, export_to = "db.d.ts")
)]
pub enum VisualPointType {
	Vrp,
	Light,
	Other,
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = visualpoint,
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct VisualPoint {
	pub id: Uuid,
	pub name: String,
	pub description: Option<String>,
	#[diesel(column_name = "type_")]
	pub kind: VisualPointType,
	pub location: Point,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = visualpoint, check_for_backend(Pg))]
pub struct NewVisualPoint<'a> {
	pub id: Option<Uuid>,
	pub name: &'a str,
	pub description: Option<&'a str>,
	#[diesel(column_name = "type_")]
	pub kind: VisualPointType,
	pub location: Point,
	pub source: Option<Uuid>,
}

impl NewVisualPoint<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(
		&self,
		mut conn: &Connection,
	) -> QueryResult<VisualPoint> {
		diesel::insert_into(visualpoint::table)
			.values(self)
			.returning(VisualPoint::as_returning())
			.get_result(&mut conn)
			.await
	}
}
