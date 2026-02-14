use crate::Connection;
use crate::model::{Altitude, Distance, InstrumentPoint, Source, Speed};
use crate::schema::{hold, sql_types};

use diesel::deserialize::FromSqlRow;
use diesel::expression::AsExpression;
use diesel::pg::Pg;
use diesel::prelude::*;

use diesel_async::RunQueryDsl;

use diesel_derive_composite::Composite;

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
#[diesel(sql_type = sql_types::Turndirection)]
#[cfg_attr(
	feature = "typescript",
	derive(serde::Serialize, ts_rs::TS),
	serde(rename_all = "kebab-case"),
	ts(export, export_to = "db.d.ts")
)]
pub enum TurnDirection {
	Left,
	Right,
	Other,
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = hold,
	belongs_to(InstrumentPoint, foreign_key = point),
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct Hold {
	pub id: Uuid,
	pub point: Uuid,
	pub inbound_course: f32,
	pub turn_direction: TurnDirection,
	pub length_distance: Option<Distance>,
	pub length_time: Option<f32>,
	pub upper_limit: Option<Altitude>,
	pub lower_limit: Option<Altitude>,
	pub speed_limit: Option<Speed>,
	pub instruction: Option<String>,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = hold, check_for_backend(Pg))]
pub struct NewHold<'a> {
	pub id: Option<Uuid>,
	pub point: Uuid,
	pub inbound_course: f32,
	pub turn_direction: TurnDirection,
	pub length_distance: Option<Distance>,
	pub length_time: Option<f32>,
	pub upper_limit: Option<Altitude>,
	pub lower_limit: Option<Altitude>,
	pub speed_limit: Option<Speed>,
	pub instruction: Option<&'a str>,
	pub source: Option<Uuid>,
}

impl NewHold<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Hold> {
		diesel::insert_into(hold::table)
			.values(self)
			.returning(Hold::as_returning())
			.get_result(&mut conn)
			.await
	}
}
