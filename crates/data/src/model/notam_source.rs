use crate::Connection;
use crate::model::Timestamp;
use crate::schema::notamsource::{self, columns::*};

use diesel::pg::Pg;
use diesel::prelude::*;

use diesel_async::RunQueryDsl;

use tracing::instrument;

use uuid::Uuid;

#[derive(
	Clone, Debug, PartialEq, PartialOrd, Identifiable, Queryable, Selectable,
)]
#[diesel(table_name = notamsource, check_for_backend(Pg))]
pub struct NotamSource {
	pub id: Uuid,
	pub location: Option<String>,
	pub fetched: Timestamp,
}

impl NotamSource {
	#[instrument(skip(conn))]
	pub async fn insert_new(
		location_: &str,
		mut conn: &Connection,
	) -> QueryResult<Self> {
		diesel::insert_into(notamsource::table)
			.values((location.eq(location_), fetched.eq(Timestamp::now())))
			.returning(Self::as_returning())
			.get_result(&mut conn)
			.await
	}
}
