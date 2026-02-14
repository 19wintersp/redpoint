use actix_web::Responder;
use actix_web::web::{Data, Json, Path, ServiceConfig};
use diesel::result::OptionalExtension;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use redpoint_data::model::{
	Altitude, Distance, Hold, Speed, TurnDirection
};
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use super::{Feature, FeatureType};
use crate::error::*;
use crate::state::State;

pub fn route(app: &mut ServiceConfig) {
	app.service(get);
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "api.d.ts", rename = "Hold")]
struct ApiHold {
	#[serde(flatten)]
	feature: Feature,
	point: Feature,
	inbound_course: f32,
	turn_direction: TurnDirection,
	length_distance: Option<Distance>,
	length_time: Option<f32>,
	upper_limit: Option<Altitude>,
	lower_limit: Option<Altitude>,
	speed_limit: Option<Speed>,
	instruction: Option<String>,
}

#[actix_web::get("{id}")]
async fn get(data: Data<State>, path: Path<Uuid>) -> Result<impl Responder> {
	use redpoint_data::schema::hold::*;

	let mut conn = data.database().await.log_err()?;

	let Some(hold) = table
		.filter(id.eq(path.into_inner()))
		.select(Hold::as_select())
		.first(&mut conn)
		.await
		.optional()
		.log_err()?
	else {
		return Ok(None)
	};

	Ok(Some(Json(ApiHold {
		feature: Feature {
			id: hold.id.to_string(),
			kind: FeatureType::Hold,
			title: None,
		},
		point: Feature {
			id: hold.point.to_string(),
			kind: FeatureType::InstrumentPoint,
			title: Some({
				use redpoint_data::schema::instrumentpoint::*;

				table
					.filter(id.eq(hold.point))
					.select(designator)
					.first(&mut conn)
					.await
					.log_err()?
			}),
		},
		inbound_course: hold.inbound_course,
		turn_direction: hold.turn_direction,
		length_distance: hold.length_distance,
		length_time: hold.length_time,
		upper_limit: hold.upper_limit,
		lower_limit: hold.lower_limit,
		speed_limit: hold.speed_limit,
		instruction: hold.instruction,
	})))
}
