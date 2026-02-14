use actix_web::Responder;
use actix_web::web::{Data, Json, Query, ServiceConfig};
use diesel::pg::Pg;
use diesel::prelude::QueryableByName;
use diesel::sql_types::{Double, Integer, Nullable, Text};
use diesel_async::RunQueryDsl;
use serde::Deserialize;

use super::feature::{Feature, FeatureType};
use crate::error::*;
use crate::state::State;

pub fn route(app: &mut ServiceConfig) {
	app.service(search);
}

#[derive(Deserialize)]
struct SearchQuery {
	#[serde(rename = "q")]
	text: Option<String>,
	lat: Option<f64>,
	lon: Option<f64>,
	radius: Option<f64>,
}

#[derive(QueryableByName)]
#[diesel(check_for_backend(Pg))]
struct SearchSelectResult {
	#[diesel(column_name = "type", sql_type = Integer)]
	kind: i32,
	#[diesel(sql_type = Text)]
	id: String,
	#[diesel(sql_type = Nullable<Text>)]
	title: Option<String>,
}

#[actix_web::get("")]
async fn search(
	data: Data<State>,
	Query(query): Query<SearchQuery>,
) -> Result<impl Responder> {
	if query.text.is_none() && query.radius.is_none() {
		return Ok(Json(Vec::new()))
	}

	let select = get_search_select(query.text.is_some(), query.radius.is_some());
	let results = diesel::sql_query(&select)
		.bind::<Text, _>(
			query
				.text
				.map(|text| format!("%{text}%"))
				.unwrap_or_default(),
		)
		.bind::<Double, _>(query.lon.unwrap_or(0.0))
		.bind::<Double, _>(query.lat.unwrap_or(0.0))
		.bind::<Double, _>(query.radius.unwrap_or(0.0))
		.load::<SearchSelectResult>(data.database().await.log_err()?.as_mut())
		.await
		.log_err()?;

	Ok(Json(
		results
			.into_iter()
			.map(|result| Feature {
				id: result.id,
				title: result.title,
				kind: (result.kind as usize).try_into().unwrap(),
			})
			.collect::<Vec<_>>(),
	))
}

struct FeatureTable<'a> {
	kind: FeatureType,
	table: &'a str,
	id: &'a str,
	title: &'a str,
	key: &'a str,
	geom: &'a str,
	filter: &'a str,
}

static NULL_GEOM: &str = "ST_SetSRID(ST_MakePoint(0, 0), 4326)";
static FEATURE_TABLES: &[FeatureTable] = &[
	FeatureTable {
		kind: FeatureType::Aerodrome,
		table: "aerodrome",
		id: "id",
		title: "name",
		key: "icao,iata,name",
		geom: "arp",
		filter: "",
	},
	FeatureTable {
		kind: FeatureType::Airspace,
		table: "airspace",
		id: "id",
		title: "name",
		key: "designator,name",
		geom: "area",
		filter: "where type <> 'rpz'",
	},
	FeatureTable {
		kind: FeatureType::Fir,
		table: "fir",
		id: "designator",
		title: "name",
		key: "designator,name",
		geom: "area",
		filter: "",
	},
	FeatureTable {
		kind: FeatureType::InstrumentPoint,
		table: "instrumentpoint",
		id: "id",
		title: "designator",
		key: "designator",
		geom: "location",
		filter: "where aerodrome is null and threshold is null and navaid is null",
	},
	FeatureTable {
		kind: FeatureType::Navaid,
		table: "navaidsystem",
		id: "id",
		title: "name",
		key: "designator,name",
		geom: "location",
		filter: "",
	},
	FeatureTable {
		kind: FeatureType::Obstacle,
		table: "obstacle",
		id: "id",
		title: "designator",
		key: "designator",
		geom: "location",
		filter: "",
	},
	FeatureTable {
		kind: FeatureType::Procedure,
		table: "procedure",
		id: "id",
		title: "designator",
		key: "designator",
		geom: NULL_GEOM,
		filter: "",
	},
	FeatureTable {
		kind: FeatureType::Route,
		table: "route",
		id: "id",
		title: "designator",
		key: "designator",
		geom: NULL_GEOM,
		filter: "",
	},
	FeatureTable {
		kind: FeatureType::VisualPoint,
		table: "visualpoint",
		id: "id",
		title: "name",
		key: "name,description",
		geom: "location",
		filter: "",
	},
];

fn get_search_select(text: bool, area: bool) -> String {
	format!(
		"
			with features (type, id, title, key, geom) as ({})
				select type, id, title
					from features
					where {} and {}
					limit 64;
		",
		FEATURE_TABLES
			.iter()
			.map(|table| format!(
				r"
					select {}, {}::text, {}, concat_ws('\n', {}), {}
						from {}
						{}",
				usize::from(table.kind),
				table.id,
				table.title,
				table.key,
				table.geom,
				table.table,
				table.filter,
			))
			.collect::<Vec<_>>()
			.join(" union "),
		if text { "key ilike $1" } else { "true" },
		if area {
			"ST_DWithin(geom, ST_SetSRID(ST_MakePoint($2, $3), 4326), $4)"
		} else {
			"true"
		},
	)
}
