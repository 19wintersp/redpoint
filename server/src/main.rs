mod boot;
mod config;
mod cron;
mod database;
mod error;
mod route;
mod state;
mod worker;

use std::sync::Arc;

use actix_cors::Cors;
use actix_multipart::form::MultipartFormConfig;
use actix_web::web::Data;
use actix_web::{App, HttpServer};
use anyhow::{Context, Result};
use tracing_subscriber::FmtSubscriber;

use crate::config::AppConfig;
use crate::state::State;

#[tokio::main]
async fn main() -> Result<()> {
	let subscriber = FmtSubscriber::new();
	tracing::subscriber::set_global_default(subscriber)
		.context("logging subscriber failed to register")?;

	let config = AppConfig::load().context("config load failed")?;

	boot::run(&config).await?;

	let state = Arc::new(State::new(&config).await?);

	cron::register(state.clone()).await?;

	let multipart = multipart_config(&config);
	let cors_allow_origin = config.server.cors.allow_origin;

	let mut server = HttpServer::new(move || {
		let mut cors = Cors::default()
			.allow_any_method();
		for origin in &cors_allow_origin {
			cors = cors.allowed_origin(origin);
		}

		App::new()
			.app_data(Data::from(state.clone()))
			.app_data(multipart.clone())
			.wrap(cors)
			.configure(route::route)
	});

	if let Some(workers) = config.server.worker_count {
		server = server.workers(workers.get());
	}

	server.bind(config.server.bind)?.run().await?;

	Ok(())
}

fn multipart_config(config: &AppConfig) -> MultipartFormConfig {
	let mut multipart = MultipartFormConfig::default();

	if let Some(limit) = config.server.upload_limit {
		multipart = multipart.total_limit(limit).memory_limit(limit);
	}

	multipart
}
