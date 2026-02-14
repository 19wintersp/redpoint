use actix_web::Responder;
use actix_web::web::{Data, Json, Path, ServiceConfig};
use diesel::result::OptionalExtension;
use diesel::{BelongingToDsl, ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use redpoint_data::model::{
	Aerodrome, AerodromeType, Distance, MilitaryStatus, Procedure, Runway
};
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
#[ts(export, export_to = "api.d.ts", rename = "Aerodrome")]
struct ApiAerodrome {
	#[serde(flatten)]
	feature: Feature,
	icao: Option<String>,
	iata: Option<String>,
	name: Option<String>,
	kind: AerodromeType,
	private: Option<bool>,
	military: Option<MilitaryStatus>,
	elevation: Option<Distance>,
	abandoned: Option<bool>,
	arp: Point,
	runways: Vec<ApiRunway>,
	procedures: Vec<Feature>,
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "api.d.ts", rename = "Runway")]
struct ApiRunway {
	designator: String,
	bearing: Option<f32>,
	length: Option<Distance>,
	width: Option<Distance>,
	threshold: Point,
}

#[actix_web::get("{id}")]
async fn get(data: Data<State>, path: Path<Uuid>) -> Result<impl Responder> {
	use redpoint_data::schema::aerodrome::*;

	let mut conn = data.database().await.log_err()?;

	let Some(aerodrome) = table
		.filter(id.eq(path.into_inner()))
		.select(Aerodrome::as_select())
		.first(&mut conn)
		.await
		.optional()
		.log_err()?
	else {
		return Ok(None)
	};

	let runways = Runway::belonging_to(&aerodrome)
		.select(Runway::as_select())
		.load(&mut conn)
		.await
		.log_err()?
		.into_iter()
		.map(|runway| ApiRunway {
			designator: runway.designator,
			bearing: runway.bearing,
			length: runway.length,
			width: runway.width,
			threshold: runway.centreline.points[0].into(),
		})
		.collect();

	let procedures = Procedure::belonging_to(&aerodrome)
		.select(Procedure::as_select())
		.load(&mut conn)
		.await
		.log_err()?
		.into_iter()
		.map(|procedure| Feature {
			id: procedure.id.to_string(),
			title: Some(procedure.designator),
			kind: FeatureType::Procedure,
		})
		.collect();

	Ok(Some(Json(ApiAerodrome {
		feature: Feature {
			id: aerodrome.id.to_string(),
			kind: FeatureType::Aerodrome,
			title: None,
		},
		icao: aerodrome.icao,
		iata: aerodrome.iata,
		name: aerodrome.name,
		kind: aerodrome.kind,
		private: aerodrome.private,
		military: aerodrome.military,
		elevation: aerodrome.elevation,
		abandoned: aerodrome.abandoned,
		arp: aerodrome.arp.into(),
		runways,
		procedures,
	})))
}
