use diesel::{Connection, ConnectionResult, PgConnection};
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::{AsyncConnection, AsyncPgConnection};

use crate::config::DatabaseConfig;

#[tracing::instrument]
pub async fn connect(
	config: &DatabaseConfig,
) -> ConnectionResult<AsyncPgConnection> {
	AsyncPgConnection::establish(&config.url).await
}

#[tracing::instrument]
pub fn connect_blocking(
	config: &DatabaseConfig,
) -> ConnectionResult<PgConnection> {
	PgConnection::establish(&config.url)
}

#[tracing::instrument]
pub async fn create_pool(config: &DatabaseConfig) -> Pool<AsyncPgConnection> {
	let manager = AsyncDieselConnectionManager::new(config.url.clone());

	Pool::builder(manager)
		.runtime(deadpool::Runtime::Tokio1)
		.max_size(config.pool_size.get())
		.build()
		.unwrap_or_else(|_| unreachable!("runtime was specified"))
}
