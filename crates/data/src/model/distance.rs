use diesel::deserialize::FromSqlRow;
use diesel::expression::AsExpression;
use diesel::pg::Pg;
use diesel::prelude::*;
use diesel::sql_types::Float;
use diesel_derive_composite::Composite;

use crate::schema::sql_types;

#[derive(
	Clone, Copy, Debug, PartialEq, Eq, Composite, FromSqlRow, AsExpression,
)]
#[diesel(sql_type = PgDistanceUnit)]
#[diesel_composite(postgres_type(name = "distanceunit"))]
#[cfg_attr(
	feature = "typescript",
	derive(serde::Serialize, ts_rs::TS),
	serde(rename_all = "kebab-case"),
	ts(export, export_to = "db.d.ts")
)]
pub enum DistanceUnit {
	Ft,
	M,
	Nm,
	Sm,
}

#[derive(
	Clone, Copy, Debug, PartialEq, Composite, FromSqlRow, AsExpression,
)]
#[diesel(sql_type = sql_types::Distance)]
#[cfg_attr(
	feature = "typescript",
	derive(serde::Serialize, ts_rs::TS),
	ts(export, export_to = "db.d.ts")
)]
pub struct Distance {
	#[diesel_composite(sql_type = Float)]
	pub value: f32,
	#[diesel_composite(sql_type = PgDistanceUnit)]
	pub unit: DistanceUnit,
}

#[declare_sql_function]
extern "SQL" {
	#[sql_name = "distancetosi"]
	fn distance_to_si(distance: sql_types::Distance) -> Float;
}
