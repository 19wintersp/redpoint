mod meteo;

use std::sync::Arc;

use anyhow::Result;

use crate::state::State;

pub async fn register(state: Arc<State>) -> Result<()> {
	state
		.clone()
		.worker
		.run_periodic(meteo::builder(state.clone())?, meteo::PERIOD)
		.await?;

	Ok(())
}
