use actix_web::Responder;
use actix_web::web::{Data, Json, Path, ServiceConfig};
use diesel::result::OptionalExtension;
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use redpoint_data::model::{Procedure, ProcedureType};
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
#[ts(export, export_to = "api.d.ts", rename = "Procedure")]
struct ApiProcedure {
	#[serde(flatten)]
	feature: Feature,
	designator: String,
	#[serde(rename = "type")]
	kind: ProcedureType,
	instruction: Option<String>,
	rnp: Option<f32>,
	aerodrome: Option<Feature>,
}

#[actix_web::get("{id}")]
async fn get(data: Data<State>, path: Path<Uuid>) -> Result<impl Responder> {
	use redpoint_data::schema::procedure::*;

	let mut conn = data.database().await.log_err()?;

	let Some(procedure) = table
		.filter(id.eq(path.into_inner()))
		.select(Procedure::as_select())
		.first(&mut conn)
		.await
		.optional()
		.log_err()?
	else {
		return Ok(None)
	};

	Ok(Some(Json(ApiProcedure {
		feature: Feature {
			id: procedure.id.to_string(),
			kind: FeatureType::Procedure,
			title: None,
		},
		designator: procedure.designator,
		kind: procedure.kind,
		instruction: procedure.instruction,
		rnp: procedure.rnp,
		aerodrome: if let Some(aerodrome_id) = procedure.aerodrome {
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
		} else {
			None
		},
	})))
}
