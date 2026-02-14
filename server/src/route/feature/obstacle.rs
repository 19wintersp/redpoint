use actix_web::Responder;
use actix_web::web::{Data, Json, Path, ServiceConfig};
use diesel::result::OptionalExtension;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use redpoint_data::model::{Distance, Obstacle};
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use super::{Feature, FeatureType, Point};
use crate::error::*;
use crate::state::State;

pub fn route(app: &mut ServiceConfig) {
	app.service(get);
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "api.d.ts", rename = "Obstacle")]
struct ApiObstacle {
	#[serde(flatten)]
	feature: Feature,
	designator: Option<String>,
	#[serde(rename = "type")]
	kind: Option<String>,
	lighted: Option<bool>,
	multiple: Option<bool>,
	elevation: Option<Distance>,
	location: Point,
}

#[actix_web::get("{id}")]
async fn get(data: Data<State>, path: Path<Uuid>) -> Result<impl Responder> {
	use redpoint_data::schema::obstacle::*;

	let mut conn = data.database().await.log_err()?;

	let Some(obstacle) = table
		.filter(id.eq(path.into_inner()))
		.select(Obstacle::as_select())
		.first(&mut conn)
		.await
		.optional()
		.log_err()?
	else {
		return Ok(None)
	};

	Ok(Some(Json(ApiObstacle {
		feature: Feature {
			id: obstacle.id.to_string(),
			kind: FeatureType::Obstacle,
			title: None,
		},
		designator: obstacle.designator,
		kind: obstacle.kind,
		lighted: obstacle.lighted,
		multiple: obstacle.multiple,
		elevation: obstacle.elevation,
		location: obstacle.location.into(),
	})))
}
