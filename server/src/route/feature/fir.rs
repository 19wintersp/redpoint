use actix_web::Responder;
use actix_web::web::{Data, Json, Path, ServiceConfig};
use diesel::result::OptionalExtension;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use redpoint_data::model::Fir;
use serde::Serialize;
use ts_rs::TS;

use super::{Feature, FeatureType};
use crate::error::*;
use crate::state::State;

pub fn route(app: &mut ServiceConfig) {
	app.service(get);
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "api.d.ts", rename = "Fir")]
struct ApiFir {
	#[serde(flatten)]
	feature: Feature,
	designator: String,
	name: String,
}

#[actix_web::get("{designator}")]
async fn get(data: Data<State>, path: Path<String>) -> Result<impl Responder> {
	use redpoint_data::schema::fir::*;

	let mut conn = data.database().await.log_err()?;

	let Some(fir) = table
		.filter(designator.eq(path.into_inner()))
		.select(Fir::as_select())
		.first(&mut conn)
		.await
		.optional()
		.log_err()?
	else {
		return Ok(None)
	};

	Ok(Some(Json(ApiFir {
		feature: Feature {
			id: fir.designator.clone(),
			kind: FeatureType::Fir,
			title: None,
		},
		designator: fir.designator,
		name: fir.name,
	})))
}
