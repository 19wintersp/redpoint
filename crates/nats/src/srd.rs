use std::borrow::Cow;
use std::collections::HashMap;
use std::io::{Read, Seek};

use anyhow::{Error, Result};
use calamine::{DataType, Reader, Xlsx};
use diesel::Insertable;
use diesel_async::RunQueryDsl;
use redpoint_data::model::{
	Altitude, Distance, DistanceUnit, NewPreferredRoute, VerticalDatum,
};
use redpoint_data::{Connection, Importer};
use uuid::Uuid;

static WORKSHEET_INFO: &str = "What's New";
static WORKSHEET_DATA: &str = "Routes";
static WORKSHEET_NOTES: &str = "Notes";

static NOTE_PREFIX: &str = "Note ";

const INSERT_BATCH_SIZE: usize = 256;

pub struct Srd<R> {
	sheets: Xlsx<R>,
	title: Option<String>,
}

impl<R: Read + Seek> Srd<R> {
	pub fn new(reader: R) -> Result<Self> {
		let mut sheets: Xlsx<_> = calamine::open_workbook_from_rs(reader)?;
		let title = sheets
			.worksheet_range(WORKSHEET_INFO)
			.ok()
			.as_ref()
			.and_then(|sheet| sheet.get_value((0, 0)))
			.map(|cell| {
				let value = cell.to_string();
				value
					.split_once(" - ")
					.map(|(_, r)| r.to_string())
					.unwrap_or(value)
			});

		Ok(Self { sheets, title })
	}
}

impl<R: Read + Seek + Send + 'static> Importer for Srd<R> {
	type Error = Error;

	fn description(&self) -> Cow<'_, str> {
		Cow::Borrowed(self.title.as_ref().map(|s| s.as_str()).unwrap_or("SRD"))
	}

	fn import(
		mut self,
		conn: &mut Connection,
		source: Uuid,
	) -> impl Future<Output = Result<(), Self::Error>> + Send {
		async move {
			let routes = tokio::task::spawn_blocking(move || -> Result<_> {
				let notes = {
					let mut notes = HashMap::new();
					let mut note_index = String::new();
					let mut note_content = Vec::<String>::new();

					for row in self.sheets.worksheet_range(WORKSHEET_NOTES)?.rows() {
						let Some(value) = row.get(0).and_then(|cell| cell.as_string())
						else {
							continue;
						};

						if let Some(value) = value.strip_prefix(NOTE_PREFIX) {
							if note_index.len() > 0 && note_content.len() > 0 {
								notes.insert(
									std::mem::take(&mut note_index),
									std::mem::take(&mut note_content),
								);
							}

							note_index = value.into();
						} else {
							note_content.push(value.into());
						}
					}

					notes.insert(
						std::mem::take(&mut note_index),
						std::mem::take(&mut note_content),
					);

					notes
				};

				let sheet = self.sheets.worksheet_range(WORKSHEET_DATA)?;

				let routes = sheet
					.rows()
					.skip(1)
					.filter(|row| row.len() >= 8)
					.filter_map(|row| -> Option<_> {
						let adep = row[0].to_string();
						let ades = row[6].to_string();
						let route = format!(
							"{} {} {}",
							&row[1].to_string(),
							row[4].get_string()?,
							&row[5].to_string()
						);
						let min = row[2].to_string();
						let max = row[3].to_string();
						let description = row[7]
							.get_string()
							.map(|description| {
								description
									.split_whitespace()
									.filter_map(|word| notes.get(word))
									.flatten()
									.map(|s| s.as_str())
									.collect::<Vec<_>>()
							})
							.filter(|notes| notes.len() > 0)
							.map(|notes| notes.join("\n"));

						Some((adep, ades, route, min, max, description))
					})
					.collect::<Vec<_>>();

				Ok(routes)
			})
			.await??;

			let routes = routes
				.iter()
				.map(
					|(adep, ades, route, min, max, description)| NewPreferredRoute {
						id: None,
						start_point: adep,
						end_point: ades,
						route: route.trim(),
						upper_limit: parse_altitude(&max),
						lower_limit: parse_altitude(&min),
						description: description.as_ref().map(|s| s.as_str()),
						source: Some(source),
					},
				)
				.collect::<Vec<_>>();

			for batch in routes.chunks(INSERT_BATCH_SIZE) {
				batch
					.insert_into(redpoint_data::schema::preferredroute::table)
					.execute(conn)
					.await?;
			}

			Ok(())
		}
	}
}

fn parse_altitude(alt: &str) -> Option<Altitude> {
	if matches!(alt, "MC" | "660") {
		None
	} else {
		alt
			.parse::<f32>()
			.map(|alt| Altitude {
				datum: if alt < 60.0 {
					VerticalDatum::Msl
				} else {
					VerticalDatum::Std
				},
				distance: Distance {
					value: alt * 100.0,
					unit: DistanceUnit::Ft,
				},
			})
			.inspect_err(|_| tracing::warn!("invalid altitude {alt:?}"))
			.ok()
	}
}
