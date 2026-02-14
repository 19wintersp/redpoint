use anyhow::Result;
use diesel_async::AsyncPgConnection;
use diesel_async::pooled_connection::deadpool::{Object, Pool, PoolError};
use redpoint_tiles::{TileServer, TileServerConfig};

use crate::config::AppConfig;
use crate::database;
use crate::worker::Worker;

pub struct State {
	pub database: Pool<AsyncPgConnection>,
	pub worker: Worker,
	pub tiles: TileServer,
}

impl State {
	pub async fn new(config: &AppConfig) -> Result<Self> {
		Ok(Self {
			database: database::create_pool(&config.database).await,
			worker: Worker::new().await?,
			tiles: TileServer::new(TileServerConfig {
				database_url: config.database.url.clone(),
				cache_size: config.server.tile_cache_size,
			})
			.await
			.map_err(|err| anyhow::anyhow!("{err}"))?,
		})
	}

	#[tracing::instrument(skip_all)]
	pub async fn database(&self) -> Result<Object<AsyncPgConnection>, PoolError> {
		self.database.get().await
	}
}
