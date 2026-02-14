// GET /api/feature/aerodrome/{id}
// GET /api/feature/.../{id}

mod aerodrome;
mod airspace;
mod fir;
mod hold;
mod instrument_point;
mod navaid;
mod obstacle;
mod procedure;
mod route;
mod visual_point;

use actix_web::web::{self, ServiceConfig};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub fn route(app: &mut ServiceConfig) {
	app
		.service(web::scope("/aerodrome").configure(aerodrome::route))
		.service(web::scope("/airspace").configure(airspace::route))
		.service(web::scope("/fir").configure(fir::route))
		.service(web::scope("/hold").configure(hold::route))
		.service(web::scope("/instrument-point").configure(instrument_point::route))
		.service(web::scope("/navaid").configure(navaid::route))
		.service(web::scope("/obstacle").configure(obstacle::route))
		.service(web::scope("/procedure").configure(procedure::route))
		.service(web::scope("/route").configure(route::route))
		.service(web::scope("/visual-point").configure(visual_point::route));
}

#[derive(Clone, Serialize, TS)]
#[ts(export, export_to = "api.d.ts")]
pub(super) struct Feature {
	pub id: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[ts(optional)]
	pub title: Option<String>,
	#[serde(rename = "type")]
	pub kind: FeatureType,
}

#[derive(Clone, Copy, Deserialize, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export, export_to = "api.d.ts")]
pub(super) enum FeatureType {
	Aerodrome,
	Airspace,
	Fir,
	Hold,
	InstrumentPoint,
	Navaid,
	Obstacle,
	Procedure,
	Route,
	VisualPoint,
}

impl From<FeatureType> for usize {
	fn from(from: FeatureType) -> usize {
		from as usize
	}
}

impl TryFrom<usize> for FeatureType {
	type Error = ();

	fn try_from(from: usize) -> Result<Self, ()> {
		Ok(match from {
			0 => Self::Aerodrome,
			1 => Self::Airspace,
			2 => Self::Fir,
			3 => Self::Hold,
			4 => Self::InstrumentPoint,
			5 => Self::Navaid,
			6 => Self::Obstacle,
			7 => Self::Procedure,
			8 => Self::Route,
			9 => Self::VisualPoint,
			_ => return Err(()),
		})
	}
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "api.d.ts")]
struct Point {
	lat: f64,
	lon: f64,
}

impl From<postgis_diesel::types::Point> for Point {
	fn from(from: postgis_diesel::types::Point) -> Self {
		Self {
			lat: from.y,
			lon: from.x,
		}
	}
}
