use actix_web::Responder;
use actix_web::web::{Data, Json, Path, ServiceConfig};
use diesel::result::OptionalExtension;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use redpoint_data::model::{VisualPoint, VisualPointType};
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
#[ts(export, export_to = "api.d.ts", rename = "VisualPoint")]
struct ApiVisualPoint {
	#[serde(flatten)]
	feature: Feature,
	name: String,
	description: Option<String>,
	#[serde(rename = "type")]
	kind: VisualPointType,
	location: Point,
}

#[actix_web::get("{id}")]
async fn get(data: Data<State>, path: Path<Uuid>) -> Result<impl Responder> {
	use redpoint_data::schema::visualpoint::*;

	let mut conn = data.database().await.log_err()?;

	let Some(point) = table
		.filter(id.eq(path.into_inner()))
		.select(VisualPoint::as_select())
		.first(&mut conn)
		.await
		.optional()
		.log_err()?
	else {
		return Ok(None)
	};

	Ok(Some(Json(ApiVisualPoint {
		feature: Feature {
			id: point.id.to_string(),
			kind: FeatureType::VisualPoint,
			title: None,
		},
		name: point.name,
		description: point.description,
		kind: point.kind,
		location: point.location.into(),
	})))
}
