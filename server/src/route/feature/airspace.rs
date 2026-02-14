use actix_web::Responder;
use actix_web::web::{Data, Json, Path, ServiceConfig};
use diesel::result::OptionalExtension;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use redpoint_data::model::{
	Airspace, AirspaceClass, AirspaceType, Altitude, MilitaryStatus,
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
#[ts(export, export_to = "api.d.ts", rename = "Airspace")]
struct ApiAirspace {
	#[serde(flatten)]
	feature: Feature,
	kind: AirspaceType,
	designator: Option<String>,
	name: Option<String>,
	military: Option<MilitaryStatus>,
	upper_limit: Option<AirspaceVerticalLimit>,
	lower_limit: Option<AirspaceVerticalLimit>,
	conditional: Option<bool>,
	class: Option<AirspaceClass>,
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "api.d.ts")]
struct AirspaceVerticalLimit {
	limit: Altitude,
	bound: Option<Altitude>,
}

fn limit(
	limit: Option<Altitude>,
	bound: Option<Altitude>,
) -> Option<AirspaceVerticalLimit> {
	limit.map(|limit| AirspaceVerticalLimit { limit, bound })
}

#[actix_web::get("{id}")]
async fn get(data: Data<State>, path: Path<Uuid>) -> Result<impl Responder> {
	use redpoint_data::schema::airspace::*;

	let mut conn = data.database().await.log_err()?;

	let Some(airspace) = table
		.filter(id.eq(path.into_inner()))
		.select(Airspace::as_select())
		.first(&mut conn)
		.await
		.optional()
		.log_err()?
	else {
		return Ok(None)
	};

	Ok(Some(Json(ApiAirspace {
		feature: Feature {
			id: airspace.id.to_string(),
			kind: FeatureType::Airspace,
			title: None,
		},
		kind: airspace.kind,
		designator: airspace.designator,
		name: airspace.name,
		military: airspace.military,
		upper_limit: limit(airspace.upper_limit, airspace.maximum_limit),
		lower_limit: limit(airspace.lower_limit, airspace.minimum_limit),
		conditional: airspace.conditional,
		class: airspace.class,
	})))
}
