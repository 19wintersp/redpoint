mod migrate;
mod seed;

use anyhow::{Context, Error, Result};

use crate::config::AppConfig;
use crate::database;

#[tracing::instrument(skip_all)]
pub async fn run(config: &AppConfig) -> Result<()> {
	let conn = database::connect(&config.database)
		.await
		.context("database connection failed")?;
	migrate::migrate_database(conn)
		.await
		.context("database migrations failed")?;

	let config = config.clone();
	tokio::task::spawn_blocking(move || {
		let mut conn = database::connect_blocking(&config.database)
			.context("database connection failed")?;
		seed::seed_database(&mut conn).context("database seeding failed")?;

		Ok::<_, Error>(())
	})
	.await??;

	Ok(())
}
