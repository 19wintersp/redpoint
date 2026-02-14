use actix_web::Responder;
use actix_web::web::{Data, Json, Path, ServiceConfig};
use diesel::result::OptionalExtension;
use diesel::{BelongingToDsl, ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use redpoint_data::model::{
	Distance, InstrumentPoint, Navaid, NavaidSystem, NavaidSystemComponent,
	NavaidType,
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
#[ts(export, export_to = "api.d.ts", rename = "Navaid")]
struct ApiNavaid {
	#[serde(flatten)]
	feature: Feature,
	designator: String,
	name: Option<String>,
	location: Option<Point>,
	components: Vec<ApiNavaidComponent>,
	points: Vec<Feature>,
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "api.d.ts", rename = "NavaidComponent")]
struct ApiNavaidComponent {
	#[serde(rename = "type")]
	kind: NavaidType,
	channel: Option<String>,
	angle: Option<f32>,
	distance: Option<Distance>,
	location: Point,
	designator: Option<String>,
}

#[actix_web::get("{id}")]
async fn get(data: Data<State>, path: Path<Uuid>) -> Result<impl Responder> {
	use redpoint_data::schema::navaidsystem::*;

	let mut conn = data.database().await.log_err()?;

	let Some(navaid) = table
		.filter(id.eq(path.into_inner()))
		.select(NavaidSystem::as_select())
		.first(&mut conn)
		.await
		.optional()
		.log_err()?
	else {
		return Ok(None)
	};

	let components = NavaidSystemComponent::belonging_to(&navaid)
		.inner_join(redpoint_data::schema::navaid::table)
		.select(Navaid::as_select())
		.load(&mut conn)
		.await
		.log_err()?
		.into_iter()
		.map(|component| ApiNavaidComponent {
			kind: component.kind,
			channel: component.channel,
			angle: component.angle,
			distance: component.distance,
			location: component.location.into(),
			designator: component.designator,
		})
		.collect();
	let points = InstrumentPoint::belonging_to(&navaid)
		.select(InstrumentPoint::as_select())
		.load(&mut conn)
		.await
		.log_err()?
		.into_iter()
		.map(|point| Feature {
			id: point.id.to_string(),
			title: Some(point.designator),
			kind: FeatureType::InstrumentPoint,
		})
		.collect();

	Ok(Some(Json(ApiNavaid {
		feature: Feature {
			id: navaid.id.to_string(),
			kind: FeatureType::Navaid,
			title: None,
		},
		designator: navaid.designator,
		name: navaid.name,
		location: navaid.location.map(|point| point.into()),
		components,
		points,
	})))
}
