use actix_web::Responder;
use actix_web::web::{Data, Path, ServiceConfig};
use diesel::{ExpressionMethods, QueryDsl};
use diesel_async::RunQueryDsl;

use crate::error::*;
use crate::state::State;

pub fn route(app: &mut ServiceConfig) {
	app.service(metar).service(taf).service(sigmet);
}

#[actix_web::get("/metar/{station}")]
async fn metar(
	data: Data<State>,
	path: Path<String>,
) -> Result<Option<impl Responder>> {
	use redpoint_data::schema::metar;

	let mut metar = metar::table.select(metar::raw)
		.filter(metar::station.eq(path.into_inner()))
		.load::<String>(data.database().await.log_err()?.as_mut())
		.await
		.log_err()?;

	Ok(metar.pop())
}

#[actix_web::get("/taf/{station}")]
async fn taf(
	data: Data<State>,
	path: Path<String>,
) -> Result<Option<impl Responder>> {
	use redpoint_data::schema::taf;

	let mut taf = taf::table.select(taf::raw)
		.filter(taf::station.eq(path.into_inner()))
		.load::<String>(data.database().await.log_err()?.as_mut())
		.await
		.log_err()?;

	Ok(taf.pop())
}

#[actix_web::get("/sigmet/{fir}/{series}")]
async fn sigmet(
	data: Data<State>,
	path: Path<(String, String)>,
) -> Result<Option<impl Responder>> {
	use redpoint_data::schema::sigmet;

	let (fir, series) = path.into_inner();

	let mut sigmet = sigmet::table.select(sigmet::raw)
		.filter(sigmet::fir.eq(fir))
		.filter(sigmet::series.eq(series))
		.load::<String>(data.database().await.log_err()?.as_mut())
		.await
		.log_err()?;

	Ok(sigmet.pop())
}
