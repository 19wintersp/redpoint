use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;

use crate::state::State;

pub const PERIOD: Duration = Duration::from_mins(15);

type F = Pin<Box<dyn Future<Output = ()> + Send>>;
pub fn builder(
	state: Arc<State>,
) -> Result<impl FnMut() -> F + Send + Sync + 'static> {
	let client = Arc::new(redpoint_meteo::Client::new()?);

	Ok(move || {
		let state = state.clone();
		let client = client.clone();

		let future: F = Box::pin(async move {
			match state.database().await {
				Ok(mut database) => match client.import_all(database.as_mut()).await {
					Ok(_) => tracing::debug!("updated meteo data"),
					Err(err) => tracing::error!("meteo import: {err}"),
				},
				Err(err) => tracing::error!("database connect: {err}"),
			}
		});
		future
	})
}
