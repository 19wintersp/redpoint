use crate::Connection;
use crate::model::{Aerodrome, MilitaryStatus, Source};
use crate::schema::{sql_types, unit};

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
#[diesel(sql_type = sql_types::Unittype)]
pub enum UnitType {
	Area,
	Aerodrome,
	Approach,
	Atsu,
	Meteorological,
	Military,
	Other,
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = unit,
	belongs_to(Aerodrome, foreign_key = aerodrome),
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct Unit {
	pub id: Uuid,
	pub name: Option<String>,
	pub designator: Option<String>,
	#[diesel(column_name = "type_")]
	pub kind: UnitType,
	pub military: Option<MilitaryStatus>,
	pub aerodrome: Option<Uuid>,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = unit, check_for_backend(Pg))]
pub struct NewUnit<'a> {
	pub id: Option<Uuid>,
	pub name: Option<&'a str>,
	pub designator: Option<&'a str>,
	#[diesel(column_name = "type_")]
	pub kind: UnitType,
	pub military: Option<MilitaryStatus>,
	pub aerodrome: Option<Uuid>,
	pub source: Option<Uuid>,
}

impl NewUnit<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Unit> {
		diesel::insert_into(unit::table)
			.values(self)
			.returning(Unit::as_returning())
			.get_result(&mut conn)
			.await
	}
}
