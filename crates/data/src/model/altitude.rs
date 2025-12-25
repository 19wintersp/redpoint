use crate::model::Distance;
use crate::schema::sql_types;

use diesel::deserialize::FromSqlRow;
use diesel::expression::AsExpression;
use diesel::pg::Pg;

use diesel_derive_composite::Composite;

#[derive(
	Clone, Copy, Debug, PartialEq, Eq, Composite, FromSqlRow, AsExpression,
)]
#[diesel(sql_type = PgVerticalDatum)]
#[diesel_composite(postgres_type(name = "verticaldatum"))]
pub enum VerticalDatum {
	Sfc,
	Msl,
	W84,
	Std,
}

#[derive(
	Clone, Copy, Debug, PartialEq, Composite, FromSqlRow, AsExpression,
)]
#[diesel(sql_type = sql_types::Altitude)]
pub struct Altitude {
	#[diesel_composite(sql_type = sql_types::Distance)]
	pub distance: Distance,
	#[diesel_composite(sql_type = PgVerticalDatum)]
	pub datum: VerticalDatum,
}
