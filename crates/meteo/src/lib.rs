mod timestamp;

use anyhow::Result;
use diesel::data_types::PgInterval;
use diesel::{BoolExpressionMethods, ExpressionMethods, Insertable, QueryDsl};
use diesel_async::RunQueryDsl;
use postgis_diesel::types::{
	GeometryContainer, LineString, MultiPolygon, Point, Polygon,
};
use redpoint_data::Connection;
use redpoint_data::model::{NewMetar, NewSigmet, NewTaf};
use redpoint_data::schema::{metar, sigmet, taf};
use reqwest::Client as HttpClient;
use reqwest::header::USER_AGENT;
use serde::Deserialize;
use serde_json::value::RawValue;
use timestamp::Timestamp;

static API_BASE_URL: &str = "https://aviationweather.gov";
static USER_AGENT_VALUE: &str =
	concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"));

static MAX_AGE_METAR: PgInterval = hours(6);
static MAX_AGE_TAF: PgInterval = hours(48);

const fn hours(hours: i64) -> PgInterval {
	PgInterval {
		microseconds: hours * 3_600_000_000,
		days: 0,
		months: 0,
	}
}

#[derive(Deserialize)]
struct Cache<D> {
	#[serde(rename = "@version")]
	version: String,
	request_index: u64,
	data: D,
}

impl<T> Cache<T> {
	fn log(&self, content: &str) {
		tracing::debug!(
			"received {content} cache version {} index {}",
			self.version,
			self.request_index,
		);
	}
}

pub struct Client {
	client: HttpClient,
	base_url: String,
}

impl Client {
	pub fn new() -> Result<Self> {
		Self::new_with_base_url(API_BASE_URL.into())
	}

	pub fn new_with_base_url(base_url: String) -> Result<Self> {
		Ok(Self {
			client: HttpClient::builder().brotli(true).build()?,
			base_url,
		})
	}

	#[tracing::instrument(skip_all)]
	pub async fn import_all(&self, conn: &mut Connection) -> Result<()> {
		conn
			.build_transaction()
			.run(|conn| {
				Box::pin(async {
					remove_expired(conn).await?;
					self.import_metar_impl(conn).await?;
					self.import_taf_impl(conn).await?;
					self.import_sigmet_impl(conn).await?;
					Ok(())
				})
			})
			.await
	}

	pub async fn import_metar(&self, conn: &mut Connection) -> Result<()> {
		conn
			.build_transaction()
			.run(|conn| Box::pin(self.import_metar_impl(conn)))
			.await
	}

	pub async fn import_taf(&self, conn: &mut Connection) -> Result<()> {
		conn
			.build_transaction()
			.run(|conn| Box::pin(self.import_taf_impl(conn)))
			.await
	}

	pub async fn import_sigmet(&self, conn: &mut Connection) -> Result<()> {
		conn
			.build_transaction()
			.run(|conn| Box::pin(self.import_sigmet_impl(conn)))
			.await
	}

	#[tracing::instrument(skip_all)]
	async fn import_metar_impl(&self, mut conn: &Connection) -> Result<()> {
		#[derive(Deserialize)]
		struct Metars {
			#[serde(rename = "METAR")]
			metars: Vec<Metar>,
		}

		#[derive(Deserialize)]
		struct Metar {
			raw_text: Option<String>,
			station_id: Option<String>,
			observation_time: Option<Timestamp>,
		}

		let cache = self.download("/data/cache/metars.cache.xml").await?;
		let cache = quick_xml::de::from_str::<Cache<Metars>>(&cache)?;

		cache.log("metar");

		let stations = cache
			.data
			.metars
			.iter()
			.filter_map(|metar| metar.station_id.as_ref())
			.collect::<Vec<_>>();
		diesel::delete(metar::table.filter(metar::station.eq_any(stations)))
			.execute(&mut conn)
			.await?;

		cache
			.data
			.metars
			.iter()
			.filter_map(|metar| {
				Some(NewMetar {
					station: metar.station_id.as_ref()?.as_str(),
					raw: metar.raw_text.as_ref()?.as_str(),
					observed: metar.observation_time.map(|ts| ts.into()),
				})
			})
			.collect::<Vec<_>>()
			.insert_into(metar::table)
			.execute(&mut conn)
			.await?;

		Ok(())
	}

	#[tracing::instrument(skip_all)]
	async fn import_taf_impl(&self, mut conn: &Connection) -> Result<()> {
		#[derive(Deserialize)]
		struct Tafs {
			#[serde(rename = "TAF")]
			tafs: Vec<Taf>,
		}

		#[derive(Deserialize)]
		struct Taf {
			raw_text: Option<String>,
			station_id: Option<String>,
			issue_time: Option<Timestamp>,
			valid_time_from: Option<Timestamp>,
			valid_time_to: Option<Timestamp>,
		}

		let cache = self.download("/data/cache/tafs.cache.xml").await?;
		let cache = quick_xml::de::from_str::<Cache<Tafs>>(&cache)?;

		cache.log("taf");

		let stations = cache
			.data
			.tafs
			.iter()
			.filter_map(|taf| taf.station_id.as_ref())
			.collect::<Vec<_>>();
		diesel::delete(taf::table.filter(taf::station.eq_any(stations)))
			.execute(&mut conn)
			.await?;

		cache
			.data
			.tafs
			.iter()
			.filter_map(|taf| {
				Some(NewTaf {
					station: taf.station_id.as_ref()?.as_str(),
					raw: taf.raw_text.as_ref()?.as_str(),
					issued: taf.issue_time.map(|ts| ts.into()),
					valid_from: taf.valid_time_from.map(|ts| ts.into()),
					valid_to: taf.valid_time_to.map(|ts| ts.into()),
				})
			})
			.collect::<Vec<_>>()
			.insert_into(taf::table)
			.execute(&mut conn)
			.await?;

		Ok(())
	}

	#[tracing::instrument(skip_all)]
	async fn import_sigmet_impl(&self, mut conn: &Connection) -> Result<()> {
		#[derive(Deserialize)]
		#[serde(rename_all = "camelCase")]
		struct Sigmet {
			fir_id: String,
			valid_time_from: Timestamp,
			valid_time_to: Timestamp,
			series_id: String,
			hazard: String,
			qualifier: Option<String>,
			raw_sigmet: String,
			#[serde(flatten)]
			geometry: Geometry,
		}

		#[derive(Deserialize)]
		#[serde(tag = "geom", content = "coords", rename_all = "UPPERCASE")]
		enum Geometry {
			Line(Vec<Coord>),
			Area(Vec<Coord>),
			Areas(Vec<Vec<Coord>>),
		}

		#[derive(Deserialize)]
		struct Coord {
			lon: f64,
			lat: f64,
		}

		let cache = self.download("/api/data/isigmet?format=json").await?;
		let cache = serde_json::from_str::<Vec<&RawValue>>(&cache)?
			.into_iter()
			.filter_map(|value| {
				Sigmet::deserialize(value)
					.inspect_err(|err| tracing::warn!("{err}"))
					.ok()
			})
			.map(|mut sigmet| {
				if let Some(qualifier) = sigmet.qualifier.take() {
					if matches!(
						qualifier.as_str(),
						"AREA"
							| "EMBD"
							| "FRQ" | "HVY"
							| "LINE"
							| "OBSC"
							| "RDOACT"
							| "SEV" | "SQL"
					) {
						sigmet.hazard = format!("{qualifier} {}", sigmet.hazard);
					}
				}

				if let Some(i) = sigmet.series_id.find(' ') {
					sigmet.series_id.replace_range(1..=i, "");
				}

				fn convert_points(coords: &Vec<Coord>) -> Vec<Point> {
					coords
						.iter()
						.map(|coord| Point::new(coord.lon, coord.lat, None))
						.collect()
				}

				fn convert_polygon(coords: &Vec<Coord>) -> Polygon<Point> {
					let mut ring = convert_points(coords);
					if !ring.is_empty() && Some(&ring[0]) != ring.last() {
						ring.push(ring[0]);
					}

					Polygon {
						rings: vec![ring],
						srid: None,
					}
				}

				let geometry = match &sigmet.geometry {
					Geometry::Line(coords) => GeometryContainer::LineString(LineString {
						points: convert_points(coords),
						srid: None,
					}),
					Geometry::Area(coords) => {
						GeometryContainer::Polygon(convert_polygon(coords))
					},
					Geometry::Areas(polygons) => {
						GeometryContainer::MultiPolygon(MultiPolygon {
							polygons: polygons.iter().map(convert_polygon).collect(),
							srid: None,
						})
					},
				};

				(sigmet, geometry)
			})
			.collect::<Vec<_>>();

		cache
			.iter()
			.map(|(sigmet, geometry)| NewSigmet {
				fir: &sigmet.fir_id,
				series: &sigmet.series_id,
				raw: &sigmet.raw_sigmet,
				hazard: &sigmet.hazard,
				geometry: &geometry,
				valid_from: Some(sigmet.valid_time_from.into()),
				valid_to: Some(sigmet.valid_time_to.into()),
			})
			.collect::<Vec<_>>()
			.insert_into(sigmet::table)
			.on_conflict_do_nothing()
			.execute(&mut conn)
			.await?;

		Ok(())
	}

	#[tracing::instrument(skip(self))]
	async fn download(&self, endpoint: &str) -> Result<String> {
		let bytes = self
			.client
			.get(format!("{}{endpoint}", self.base_url))
			.header(USER_AGENT, USER_AGENT_VALUE)
			.send()
			.await?
			.bytes()
			.await?;
		Ok(String::from_utf8_lossy(&bytes).into_owned())
	}
}

#[tracing::instrument(skip_all)]
pub async fn remove_expired(mut conn: &Connection) -> Result<()> {
	use diesel::dsl::now;

	tokio::try_join!(
		diesel::delete(
			metar::table.filter((metar::observed + MAX_AGE_METAR).lt(now)),
		)
		.execute(&mut conn),
		diesel::delete(
			taf::table.filter(
				(taf::issued + MAX_AGE_TAF)
					.lt(now)
					.or(taf::valid_to.lt(now)),
			),
		)
		.execute(&mut conn),
		diesel::delete(sigmet::table.filter(sigmet::valid_to.lt(now)))
			.execute(&mut conn),
	)
	.map(|_| ())?;

	Ok(())
}
