use std::net::{Ipv4Addr, SocketAddr};
use std::num::NonZeroUsize;

use anyhow::Result;
use config::{Config, Environment, File};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct AppConfig {
	pub server: ServerConfig,
	pub database: DatabaseConfig,
}

impl AppConfig {
	pub fn load() -> Result<Self> {
		let config = Config::builder()
			.add_source(Config::try_from(&Self::default())?)
			.add_source(File::with_name("config.toml").required(false))
			.add_source(
				Environment::with_prefix(env!("CARGO_PKG_NAME"))
					.separator("_")
					.try_parsing(true),
			)
			.build()?
			.try_deserialize::<Self>()?;

		config.database.validate()?;

		Ok(config)
	}
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ServerConfig {
	pub bind: SocketAddr,
	pub cors: ServerCorsConfig,
	pub upload_limit: Option<usize>,
	pub worker_count: Option<NonZeroUsize>,
	pub tile_cache_size: Option<u64>,
}

impl Default for ServerConfig {
	fn default() -> Self {
		Self {
			bind: (Ipv4Addr::LOCALHOST, 6606).into(),
			cors: ServerCorsConfig::default(),
			upload_limit: None,
			worker_count: None,
			tile_cache_size: None,
		}
	}
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ServerCorsConfig {
	pub allow_origin: Vec<String>,
}

impl Default for ServerCorsConfig {
	fn default() -> Self {
		ServerCorsConfig {
			// allow requests from Vite dev server URL if server is in debug mode
			#[cfg(debug_assertions)]
			allow_origin: vec!["http://localhost:5173".into()],
			#[cfg(not(debug_assertions))]
			allow_origin: Vec::new(),
		}
	}
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DatabaseConfig {
	pub url: String,
	pub pool_size: NonZeroUsize,
}

impl DatabaseConfig {
	fn validate(&self) -> Result<()> {
		anyhow::ensure!(self.url.starts_with("postgres://"), "invalid db url");
		Ok(())
	}
}

impl Default for DatabaseConfig {
	fn default() -> Self {
		Self {
			url: std::env::var("DATABASE_URL").unwrap_or(format!(
				"postgres://postgres:postgres@localhost/{}",
				env!("CARGO_PKG_NAME")
			)),
			pool_size: NonZeroUsize::new(4).unwrap(),
		}
	}
}
