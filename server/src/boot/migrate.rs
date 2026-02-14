use anyhow::Result;
use diesel_async::AsyncPgConnection;
use diesel_async::async_connection_wrapper::AsyncConnectionWrapper;

#[tracing::instrument(skip_all)]
pub async fn migrate_database(conn: AsyncPgConnection) -> Result<()> {
	tokio::task::spawn_blocking(move || {
		let mut conn = AsyncConnectionWrapper::<_>::from(conn);

		redpoint_data::migrate(&mut conn)
			.map_err(|err| anyhow::anyhow!("{err}"))?;

		Ok(())
	})
	.await?
}
