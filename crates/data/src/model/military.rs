use crate::schema::sql_types;

use diesel::deserialize::FromSqlRow;
use diesel::expression::AsExpression;
use diesel::pg::Pg;

use diesel_derive_composite::Composite;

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
#[diesel(sql_type = sql_types::Militarystatus)]
pub enum MilitaryStatus {
	Military,
	Joint,
	Other,
}
