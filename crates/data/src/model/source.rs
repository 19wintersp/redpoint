use crate::Connection;
use crate::model::Timestamp;
use crate::schema::source::{self, columns::*};

use diesel::pg::Pg;
use diesel::prelude::*;

use diesel_async::RunQueryDsl;

use tracing::instrument;

use uuid::Uuid;

#[derive(
	Clone, Debug, PartialEq, PartialOrd, Identifiable, Queryable, Selectable,
)]
#[diesel(table_name = source, check_for_backend(Pg))]
pub struct Source {
	pub id: Uuid,
	pub description: String,
	pub created: Option<Timestamp>,
}

impl Source {
	#[instrument(skip(conn))]
	pub async fn insert_new(
		source: &str,
		mut conn: &Connection,
	) -> QueryResult<Self> {
		diesel::insert_into(source::table)
			.values((description.eq(source), created.eq(Timestamp::now())))
			.returning(Self::as_returning())
			.get_result(&mut conn)
			.await
	}
}
