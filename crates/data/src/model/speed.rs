use crate::schema::sql_types;

use diesel::deserialize::FromSqlRow;
use diesel::expression::AsExpression;
use diesel::pg::Pg;
use diesel::prelude::*;
use diesel::sql_types::Float;

use diesel_derive_composite::Composite;

#[derive(
	Clone, Copy, Debug, PartialEq, Eq, Composite, FromSqlRow, AsExpression,
)]
#[diesel(sql_type = PgSpeedUnit)]
#[diesel_composite(postgres_type(name = "speedunit"))]
#[cfg_attr(
	feature = "typescript",
	derive(serde::Serialize, ts_rs::TS),
	serde(rename_all = "kebab-case"),
	ts(export, export_to = "db.d.ts")
)]
pub enum SpeedUnit {
	Knot,
	Mach,
}

#[derive(
	Clone, Copy, Debug, PartialEq, Composite, FromSqlRow, AsExpression,
)]
#[diesel(sql_type = sql_types::Speed)]
#[cfg_attr(
	feature = "typescript",
	derive(serde::Serialize, ts_rs::TS),
	ts(export, export_to = "db.d.ts")
)]
pub struct Speed {
	#[diesel_composite(sql_type = Float)]
	pub value: f32,
	#[diesel_composite(sql_type = PgSpeedUnit)]
	pub unit: SpeedUnit,
}

#[declare_sql_function]
extern "SQL" {
	#[sql_name = "speedtosi"]
	fn speed_to_si(speed: sql_types::Speed) -> Float;
}
