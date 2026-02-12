use std::borrow::Cow;

use anyhow::{Error, Result};
use csv_core::{ReadRecordResult, Reader};
use diesel::{ExpressionMethods, QueryDsl, TextExpressionMethods};
use diesel_async::RunQueryDsl;
use postgis_diesel::types::Point;
use redpoint_data::model::{
	AerodromeType, Distance, DistanceUnit, MilitaryStatus, NewAerodrome,
};
use redpoint_data::{Connection, Importer, schema};
use uuid::Uuid;

static SOURCE_DESCRIPTION: &str = "VFR database file";
static SOURCE_PATTERN: &str = "VFR database file%";

// Specified as WGS84 in specification
const SRID: Option<u32> = Some(4326);

const MAX_LINE_LEN: usize = 4096;
const MAX_FIELDS: usize = 128;

pub struct VfrDb<'a> {
	source: &'a str,
}

impl<'a> VfrDb<'a> {
	pub fn new(source: &'a str) -> Self {
		Self { source }
	}
}

impl Importer for VfrDb<'_> {
	type Error = Error;

	fn description(&self) -> Cow<'_, str> {
		Cow::Borrowed(SOURCE_DESCRIPTION)
	}

	fn import(
		self,
		conn: &mut Connection,
		source_id: Uuid,
	) -> impl Future<Output = Result<(), Self::Error>> + Send {
		async move {
			let mut source = self.source.as_bytes();
			let mut offset = 0;

			let mut reader = Reader::new();
			let mut buffer = [0; MAX_LINE_LEN];
			let mut fields = [0; MAX_FIELDS];

			macro_rules! field {
				($n:literal) => {
					&buffer[fields[$n]..fields[$n + 1]]
				};
			}

			loop {
				let (state, bytes_read, _, fields_len) =
					reader.read_record(source, &mut buffer, &mut fields[1..]);
				match state {
					ReadRecordResult::Record => (),
					ReadRecordResult::End => break,
					ReadRecordResult::InputEmpty => (),
					ReadRecordResult::OutputFull => {
						anyhow::bail!("+{offset}: line too long")
					},
					ReadRecordResult::OutputEndsFull => {
						anyhow::bail!("+{offset}: too many fields")
					},
				}

				offset += bytes_read;
				source = &source[bytes_read..];

				// Some lines are headers/separators and have fewer fields than required
				// Some aerodromes are missing coordinates, and so are useless
				if fields_len < 50 || field!(10).is_empty() {
					continue
				}

				let kind = match field!(6) {
					b"AD" => AerodromeType::Ad,
					b"HELI" => AerodromeType::Hp,
					// Ignore NAV and headers
					_ => continue,
				};
				let icao = (!field!(1).is_empty())
					.then(|| std::str::from_utf8(field!(1)))
					.transpose()?;

				if let Some(icao) = icao {
					// Do not duplicate an existing entry from another dataset
					let count: i64 = schema::aerodrome::table
						.filter(schema::aerodrome::icao.eq(icao))
						.inner_join(schema::source::table)
						.filter(schema::source::description.not_like(SOURCE_PATTERN))
						.count()
						.get_result(conn)
						.await?;

					if count > 0 {
						tracing::info!("skipping insert for {icao} as duplicate");
						continue
					}
				}

				let name = std::str::from_utf8(field!(0))?;
				// Some names are given as "[name], [county]"
				let name = name.split_once(',').map(|(name, _)| name).unwrap_or(name);
				let military = match field!(49) {
					b"MILITARY" => Some(MilitaryStatus::Military),
					b"MILITARY/CIVIL" => Some(MilitaryStatus::Joint),
					_ => None,
				};
				let elevation =
					std::str::from_utf8(field!(12))?
						.parse()
						.ok()
						.map(|value| Distance {
							value,
							unit: DistanceUnit::Ft,
						});
				let abandoned = match field!(5) {
					b"DISUSED" => Some(true),
					b"ACTIVE" => Some(false),
					_ => None,
				};
				let lat = parse_coordinate(field!(10))?;
				let lon = parse_coordinate(field!(11))?;

				NewAerodrome {
					id: None,
					icao,
					iata: None,
					name: Some(name),
					kind,
					private: None,
					military,
					elevation,
					abandoned,
					arp: Point::new(lon, lat, SRID),
					source: Some(source_id),
				}
				.insert(conn)
				.await?;
			}

			Ok(())
		}
	}
}

fn parse_coordinate(data: &[u8]) -> Result<f64> {
	let data = std::str::from_utf8(data)?.trim();
	let l = data.len();

	if l < 10 || l > 11 {
		anyhow::bail!("invalid coord {data}, expected 10-11 characters",)
	}

	let sign = if data.ends_with(['E', 'N']) {
		1.0
	} else {
		-1.0
	};

	let d = data[..l - 8].parse::<f64>()?;
	let m = data[l - 8..][..2].parse::<f64>()?;
	let s = data[l - 6..][..5].parse::<f64>()?;

	Ok(sign * (d + (m + s / 60.0) / 60.0))
}
