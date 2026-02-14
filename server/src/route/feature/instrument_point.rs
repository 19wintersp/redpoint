use actix_web::Responder;
use actix_web::web::{Data, Json, Path, ServiceConfig};
use diesel::result::OptionalExtension;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use redpoint_data::model::{Aerodrome, InstrumentPoint, Route};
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
#[ts(export, export_to = "api.d.ts", rename = "InstrumentPoint")]
struct ApiInstrumentPoint {
	#[serde(flatten)]
	feature: Feature,
	pub designator: String,
	pub designated: bool,
	pub location: Point,
	pub definition: Option<Feature>,
	pub holds: Vec<Feature>,
	pub routes: Vec<Feature>,
}

#[actix_web::get("{id}")]
async fn get(data: Data<State>, path: Path<Uuid>) -> Result<impl Responder> {
	use redpoint_data::schema::instrumentpoint::*;

	let mut conn = data.database().await.log_err()?;

	let Some(point) = table
		.filter(id.eq(path.into_inner()))
		.select(InstrumentPoint::as_select())
		.first(&mut conn)
		.await
		.optional()
		.log_err()?
	else {
		return Ok(None)
	};

	Ok(Some(Json(ApiInstrumentPoint {
		feature: Feature {
			id: point.id.to_string(),
			kind: FeatureType::InstrumentPoint,
			title: None,
		},
		designator: point.designator,
		designated: point.designated,
		location: point.location.into(),
		definition: if let Some(aerodrome_id) = point.aerodrome {
			use redpoint_data::schema::aerodrome::*;

			Some(Feature {
				id: aerodrome_id.to_string(),
				title: table
					.filter(id.eq(aerodrome_id))
					.select(name)
					.first::<Option<String>>(&mut conn)
					.await
					.log_err()?,
				kind: FeatureType::Aerodrome,
			})
		} else if let Some(threshold_id) = point.threshold {
			use redpoint_data::schema::{aerodrome, runway};

			runway::table
				.inner_join(aerodrome::table)
				.filter(runway::id.eq(threshold_id))
				.select(Aerodrome::as_select())
				.first(&mut conn)
				.await
				.optional()
				.log_err()?
				.map(|feature| Feature {
					id: feature.id.to_string(),
					title: feature.name,
					kind: FeatureType::Aerodrome,
				})
		} else if let Some(navaid_id) = point.navaid {
			use redpoint_data::schema::navaidsystem::*;

			Some(Feature {
				id: navaid_id.to_string(),
				title: table
					.filter(id.eq(navaid_id))
					.select(name)
					.first::<Option<String>>(&mut conn)
					.await
					.log_err()?,
				kind: FeatureType::Navaid,
			})
		} else {
			None
		},
		holds: {
			use redpoint_data::schema::hold;

			hold::table
				.filter(hold::point.eq(point.id))
				.select(hold::id)
				.load::<Uuid>(&mut conn)
				.await
				.log_err()?
				.into_iter()
				.map(|hold_id| Feature {
					id: hold_id.to_string(),
					title: None,
					kind: FeatureType::Hold,
				})
				.collect()
		},
		routes: {
			use redpoint_data::schema::{route, routesegment};

			routesegment::table
				.inner_join(route::table)
				.filter(routesegment::start_point.eq(point.id))
				.or_filter(routesegment::end_point.eq(point.id))
				.distinct_on(route::id)
				.select(Route::as_select())
				.load(&mut conn)
				.await
				.log_err()?
				.into_iter()
				.map(|route| Feature {
					id: route.id.to_string(),
					title: Some(route.designator),
					kind: FeatureType::Route,
				})
				.collect()
		},
	})))
}
