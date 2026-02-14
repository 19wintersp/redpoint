use actix_web::Responder;
use actix_web::http::StatusCode;
use actix_web::web::{Data, Json, Path, ServiceConfig};
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::state::State;

pub fn route(app: &mut ServiceConfig) {
	app.service(get).service(delete);
}

#[derive(Serialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export, export_to = "api.d.ts")]
enum JobState {
	Pending,
	Success,
	Failure,
}

#[actix_web::get("/{id}")]
async fn get(
	data: Data<State>,
	path: Path<Uuid>,
) -> Option<impl Responder> {
	let id = path.into_inner();

	Some(Json(match data.worker.job_result(&id)? {
		None => JobState::Pending,
		Some(Ok(_)) => JobState::Success,
		Some(Err(_)) => JobState::Failure,
	}))
}

#[actix_web::delete("/{id}")]
async fn delete(
	data: Data<State>,
	path: Path<Uuid>,
) -> Option<impl Responder> {
	let id = path.into_inner();

	let (state, status) = match data.worker.take_job_result(&id)? {
		None => (JobState::Pending, StatusCode::CONFLICT),
		Some(Ok(_)) => (JobState::Success, StatusCode::OK),
		Some(Err(_)) => (JobState::Failure, StatusCode::OK),
	};

	Some((Json(state), status))
}
