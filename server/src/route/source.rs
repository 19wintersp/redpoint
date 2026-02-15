use std::io::Cursor;

use actix_multipart::form::MultipartForm;
use actix_multipart::form::bytes::Bytes as MultipartBytes;
use actix_multipart::form::text::Text as MultipartText;
use actix_web::Responder;
use actix_web::http::StatusCode;
use actix_web::web::{Data, Json, Path, ServiceConfig};
use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use redpoint_data::model::Source;
use redpoint_data::schema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::error::*;
use crate::state::State;

#[derive(Serialize, TS)]
#[ts(export, export_to = "api.d.ts", rename = "Source")]
struct ApiSource {
	id: Uuid,
	description: String,
	created: Option<i64>,
}

impl From<Source> for ApiSource {
	fn from(source: Source) -> Self {
		Self {
			id: source.id,
			description: source.description,
			created: source.created.map(|timestamp| timestamp.to_unix()),
		}
	}
}

pub fn route(app: &mut ServiceConfig) {
	app.service(list).service(create).service(delete);
}

#[actix_web::get("")]
async fn list(data: Data<State>) -> Result<impl Responder> {
	Ok(Json(
		schema::source::table
			.select(Source::as_select())
			.load(data.database().await.log_err()?.as_mut())
			.await
			.log_err()?
			.into_iter()
			.map(|source| source.into())
			.collect::<Vec<ApiSource>>(),
	))
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export, export_to = "api.d.ts")]
enum Importer {
	Aixm,
	NatsSrd,
	NatsVfrDb,
}

#[derive(MultipartForm)]
struct CreateForm {
	importer: MultipartText<Importer>,
	file: MultipartBytes,
}

#[actix_web::post("")]
async fn create(
	data: Data<State>,
	MultipartForm(form): MultipartForm<CreateForm>,
) -> Result<impl Responder> {
	let mut conn = data.database().await.log_err()?;
	let data_copy = data.clone();

	let id = data
		.worker
		.run(async move {
			let meta = form.file.file_name.as_ref().map(|s| s.as_str());

			match form.importer.0 {
				Importer::Aixm => {
					let source = std::str::from_utf8(&form.file.data)?;
					let importer = redpoint_aixm::Message::new(source);
					redpoint_data::import(importer, meta, conn.as_mut()).await?;
				},
				Importer::NatsSrd => {
					let buffer = Cursor::new(form.file.data);
					let importer = redpoint_nats::Srd::new(buffer)?;
					redpoint_data::import(importer, meta, conn.as_mut()).await?;
				},
				Importer::NatsVfrDb => {
					let source = std::str::from_utf8(&form.file.data)?;
					let importer = redpoint_nats::VfrDb::new(source);
					redpoint_data::import(importer, meta, conn.as_mut()).await?;
				},
			}

			data_copy.tiles.invalidate_cache();

			Ok(())
		})
		.await
		.log_err()?;

	Ok((id.to_string(), StatusCode::ACCEPTED))
}

#[actix_web::delete("/{id}")]
async fn delete(data: Data<State>, path: Path<Uuid>) -> Result<impl Responder> {
	let id = path.into_inner();

	let res =
		diesel::delete(schema::source::table.filter(schema::source::id.eq(id)))
			.returning(schema::source::id)
			.get_results::<Uuid>(data.database().await.log_err()?.as_mut())
			.await
			.log_err()?;

	data.tiles.invalidate_cache();

	Ok((
		"",
		if res.is_empty() {
			StatusCode::NOT_FOUND
		} else {
			StatusCode::NO_CONTENT
		},
	))
}
