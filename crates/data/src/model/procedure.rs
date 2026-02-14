use crate::Connection;
use crate::model::{Aerodrome, Runway, Source};
use crate::schema::{
	procedure, procedurerunway, proceduretransition, sql_types,
};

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
#[diesel(sql_type = sql_types::Proceduretype)]
#[cfg_attr(
	feature = "typescript",
	derive(serde::Serialize, ts_rs::TS),
	serde(rename_all = "kebab-case"),
	ts(export, export_to = "db.d.ts")
)]
pub enum ProcedureType {
	Approach,
	Arrival,
	Departure,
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
#[diesel(sql_type = sql_types::Transitiontype)]
#[diesel_composite(rename_all = "kebab-case")]
#[cfg_attr(
	feature = "typescript",
	derive(serde::Serialize, ts_rs::TS),
	serde(rename_all = "kebab-case"),
	ts(export, export_to = "db.d.ts")
)]
pub enum TransitionType {
	Runway,
	Common,
	EnRoute,
	Approach,
	Final,
	Missed,
	EngineOut,
	Other,
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = procedure,
	belongs_to(Aerodrome, foreign_key = aerodrome),
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct Procedure {
	pub id: Uuid,
	pub designator: String,
	#[diesel(column_name = "type_")]
	pub kind: ProcedureType,
	pub instruction: Option<String>,
	pub rnp: Option<f32>,
	pub aerodrome: Option<Uuid>,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = procedure, check_for_backend(Pg))]
pub struct NewProcedure<'a> {
	pub id: Option<Uuid>,
	pub designator: &'a str,
	#[diesel(column_name = "type_")]
	pub kind: ProcedureType,
	pub instruction: Option<&'a str>,
	pub rnp: Option<f32>,
	pub aerodrome: Uuid,
	pub source: Option<Uuid>,
}

impl NewProcedure<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Procedure> {
		diesel::insert_into(procedure::table)
			.values(self)
			.returning(Procedure::as_returning())
			.get_result(&mut conn)
			.await
	}
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = proceduretransition,
	belongs_to(Procedure, foreign_key = procedure),
	check_for_backend(Pg),
)]
pub struct ProcedureTransition {
	pub id: Uuid,
	pub procedure: Uuid,
	pub designator: Option<String>,
	#[diesel(column_name = "type_")]
	pub kind: TransitionType,
	pub instruction: Option<String>,
	pub centreline: LineString<Point>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = proceduretransition, check_for_backend(Pg))]
pub struct NewProcedureTransition<'a> {
	pub id: Option<Uuid>,
	pub procedure: Uuid,
	pub designator: Option<&'a str>,
	#[diesel(column_name = "type_")]
	pub kind: TransitionType,
	pub instruction: Option<&'a str>,
	pub centreline: &'a LineString<Point>,
}

impl NewProcedureTransition<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(
		&self,
		mut conn: &Connection,
	) -> QueryResult<ProcedureTransition> {
		diesel::insert_into(proceduretransition::table)
			.values(self)
			.returning(ProcedureTransition::as_returning())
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
	table_name = procedurerunway,
	belongs_to(Procedure, foreign_key = procedure),
	belongs_to(Runway, foreign_key = runway),
	primary_key(procedure, runway),
	check_for_backend(Pg),
)]
pub struct ProcedureRunway {
	pub procedure: Uuid,
	pub runway: Uuid,
}

impl ProcedureRunway {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Self> {
		diesel::insert_into(procedurerunway::table)
			.values(self)
			.returning(Self::as_returning())
			.get_result(&mut conn)
			.await
	}
}
