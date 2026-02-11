pub mod model;
pub mod schema;

use std::borrow::Cow;

use diesel::result::Error;
pub use diesel_async::AsyncPgConnection as Connection;
use model::Source;
use uuid::Uuid;

pub trait Importer: Send {
	type Error: From<Error>;

	fn description(&self) -> Cow<'_, str>;
	fn import(
		self,
		conn: &mut Connection,
		source: Uuid,
	) -> impl Future<Output = Result<(), Self::Error>> + Send;
}

#[tracing::instrument(skip(importer, conn))]
pub async fn import<I: Importer>(
	importer: I,
	meta: Option<&str>,
	conn: &mut Connection,
) -> Result<Uuid, I::Error> {
	conn
		.build_transaction()
		.run(|conn| {
			Box::pin(async move {
				let description = importer.description();
				let source = match meta {
					Some(meta) => {
						let description = format!("{description} ({meta})");
						Source::insert_new(&description, conn).await
					},
					None => Source::insert_new(&description, conn).await,
				}?;

				importer.import(conn, source.id).await.map(|_| source.id)
			})
		})
		.await
}

#[cfg(feature = "diesel_migrations")]
mod migrations {
	use diesel::migration::Result as MigrationResult;
	use diesel::pg::Pg;
	use diesel_migrations::{
		EmbeddedMigrations, MigrationHarness, embed_migrations,
	};

	const MIGRATIONS: EmbeddedMigrations =
		embed_migrations!("../../database/migrations/");

	pub fn migrate(conn: &mut impl MigrationHarness<Pg>) -> MigrationResult<()> {
		conn.run_pending_migrations(MIGRATIONS)?;

		Ok(())
	}
}

#[cfg(feature = "diesel_migrations")]
pub use migrations::*;
