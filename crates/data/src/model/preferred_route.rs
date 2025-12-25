use crate::Connection;
use crate::model::{Altitude, Source};
use crate::schema::preferredroute;

use diesel::pg::Pg;
use diesel::prelude::*;

use diesel_async::RunQueryDsl;

use tracing::instrument;

use uuid::Uuid;

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = preferredroute,
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct PreferredRoute {
	pub id: Uuid,
	pub start_point: String,
	pub end_point: String,
	pub route: String,
	pub upper_limit: Option<Altitude>,
	pub lower_limit: Option<Altitude>,
	pub description: Option<String>,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = preferredroute, check_for_backend(Pg))]
pub struct NewPreferredRoute<'a> {
	pub id: Option<Uuid>,
	pub start_point: &'a str,
	pub end_point: &'a str,
	pub route: &'a str,
	pub upper_limit: Option<Altitude>,
	pub lower_limit: Option<Altitude>,
	pub description: Option<&'a str>,
	pub source: Option<Uuid>,
}

impl NewPreferredRoute<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(
		&self,
		mut conn: &Connection,
	) -> QueryResult<PreferredRoute> {
		diesel::insert_into(preferredroute::table)
			.values(self)
			.returning(PreferredRoute::as_returning())
			.get_result(&mut conn)
			.await
	}
}
