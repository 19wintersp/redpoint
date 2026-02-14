mod feature;
mod job;
mod meteo;
mod search;
mod source;

use actix_files::Files;
use actix_web::web::{self, Data, Path, ServiceConfig};
use actix_web::{HttpRequest, Responder, get};

use crate::state::State;

static STATIC_DIR: &str = "build";

pub fn route(app: &mut ServiceConfig) {
	app
		.service(tiles)
		.service(
			web::scope("/api")
				.service(web::scope("/feature").configure(feature::route))
				.service(web::scope("/job").configure(job::route))
				.service(web::scope("/meteo").configure(meteo::route))
				.service(web::scope("/search").configure(search::route))
				.service(web::scope("/source").configure(source::route))
		)
		.service(Files::new("/", STATIC_DIR).index_file("index.html"));
}

#[get("/tile/{z}/{x}/{y}")]
async fn tiles(
	req: HttpRequest,
	data: Data<State>,
	path: Path<(u8, u32, u32)>,
) -> impl Responder {
	let (z, x, y) = path.into_inner();
	data.tiles.get(z, x, y, req).await
}
