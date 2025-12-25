use crate::Connection;
use crate::model::{Distance, Source};
use crate::schema::obstacle;

use diesel::pg::Pg;
use diesel::prelude::*;

use diesel_async::RunQueryDsl;

use postgis_diesel::types::Point;

use tracing::instrument;

use uuid::Uuid;

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = obstacle,
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct Obstacle {
	pub id: Uuid,
	pub designator: Option<String>,
	#[diesel(column_name = "type_")]
	pub kind: Option<String>,
	pub lighted: Option<bool>,
	pub multiple: Option<bool>,
	pub elevation: Option<Distance>,
	pub location: Point,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = obstacle, check_for_backend(Pg))]
pub struct NewObstacle<'a> {
	pub id: Option<Uuid>,
	pub designator: Option<&'a str>,
	#[diesel(column_name = "type_")]
	pub kind: Option<&'a str>,
	pub lighted: Option<bool>,
	pub multiple: Option<bool>,
	pub elevation: Option<Distance>,
	pub location: Point,
	pub source: Option<Uuid>,
}

impl NewObstacle<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Obstacle> {
		diesel::insert_into(obstacle::table)
			.values(self)
			.returning(Obstacle::as_returning())
			.get_result(&mut conn)
			.await
	}
}
