use std::collections::HashMap;
use std::convert::identity;

use actix_web::Responder;
use actix_web::web::{Data, Json, Path, ServiceConfig};
use diesel::result::OptionalExtension;
use diesel::{
	BelongingToDsl, CombineDsl, ExpressionMethods, JoinOnDsl, QueryDsl,
	SelectableHelper,
};
use diesel_async::RunQueryDsl;
use redpoint_data::model::{
	Altitude, InstrumentPoint, MilitaryStatus, Route, RouteSegment, RouteType,
};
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
#[ts(export, export_to = "api.d.ts", rename = "Route")]
struct ApiRoute {
	#[serde(flatten)]
	feature: Feature,
	#[serde(rename = "type")]
	kind: RouteType,
	designator: String,
	military: Option<MilitaryStatus>,
	sections: Vec<ApiRouteSection>,
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "api.d.ts", rename = "RouteSection", concrete(F = Feature))]
struct ApiRouteSection<F = Feature> {
	points: Vec<ApiRoutePoint<F>>,
	segments: Vec<ApiRouteSegment>,
}

impl<F> ApiRouteSection<F> {
	fn reverse(&mut self) {
		self.points.reverse();
		self.segments.reverse();
		for segment in self.segments.iter_mut() {
			std::mem::swap(&mut segment.forward, &mut segment.reverse);
		}
	}
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "api.d.ts", rename = "RoutePoint", concrete(F = Feature))]
struct ApiRoutePoint<F> {
	point: F,
	report: bool,
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "api.d.ts", rename = "RouteSegment")]
struct ApiRouteSegment {
	forward: bool,
	reverse: bool,
	upper_limit: Option<Altitude>,
	lower_limit: Option<Altitude>,
	rnp: Option<f32>,
	conditional: Option<bool>,
}

#[actix_web::get("{id}")]
async fn get(data: Data<State>, path: Path<Uuid>) -> Result<impl Responder> {
	use redpoint_data::schema::route::*;

	let mut conn = data.database().await.log_err()?;

	let Some(route) = table
		.filter(id.eq(path.into_inner()))
		.select(Route::as_select())
		.first(&mut conn)
		.await
		.optional()
		.log_err()?
	else {
		return Ok(None)
	};

	let segments = RouteSegment::belonging_to(&route)
		.select(RouteSegment::as_select())
		.load(&mut conn)
		.await
		.log_err()?;
	let points = {
		use redpoint_data::schema::{instrumentpoint, routesegment};

		RouteSegment::belonging_to(&route)
			.inner_join(
				instrumentpoint::table
					.on(instrumentpoint::id.eq(routesegment::start_point)),
			)
			.select(InstrumentPoint::as_select())
			.union(
				RouteSegment::belonging_to(&route)
					.inner_join(
						instrumentpoint::table
							.on(instrumentpoint::id.eq(routesegment::end_point)),
					)
					.select(InstrumentPoint::as_select()),
			)
			.load(&mut conn)
			.await
			.log_err()?
			.into_iter()
			.map(|point| {
				(
					point.id,
					Feature {
						id: point.id.to_string(),
						title: Some(point.designator),
						kind: FeatureType::InstrumentPoint,
					},
				)
			})
			.collect::<HashMap<_, _>>()
	};

	Ok(Some(Json(ApiRoute {
		feature: Feature {
			id: route.id.to_string(),
			kind: FeatureType::Route,
			title: None,
		},
		kind: route.kind,
		designator: route.designator,
		military: route.military,
		sections: construct_sections(segments)
			.into_iter()
			.map(|section| ApiRouteSection {
				points: section
					.points
					.into_iter()
					.map(|point| ApiRoutePoint {
						point: points[&point.point].clone(),
						report: point.report,
					})
					.collect(),
				segments: section.segments,
			})
			.collect(),
	})))
}

fn construct_sections(
	segments: Vec<RouteSegment>,
) -> Vec<ApiRouteSection<Uuid>> {
	enum Section {
		Section(ApiRouteSection<Uuid>),
		Pointer(usize),
	}

	let mut counter = 0;
	let mut sections = HashMap::<usize, Section>::new();
	let mut tails = HashMap::<Uuid, usize>::new();

	for segment in segments {
		let section_id = if let Some(mut i) = tails.remove(&segment.start_point) {
			loop {
				match sections.get_mut(&i).unwrap() {
					Section::Section(section) => {
						if segment.start_point == section.points[0].point {
							section.reverse();
						}

						break i
					},
					Section::Pointer(next) => i = *next,
				}
			}
		} else {
			let section = ApiRouteSection {
				points: vec![ApiRoutePoint {
					point: segment.start_point,
					report: false,
				}],
				segments: Vec::new(),
			};

			counter += 1;
			sections.insert(counter, Section::Section(section));

			tails.insert(segment.start_point, counter);

			counter
		};

		let Section::Section(section) = sections.get_mut(&section_id).unwrap()
		else {
			unreachable!()
		};

		if segment.report_start == Some(true) {
			section.points.last_mut().unwrap().report = true;
		}

		section.segments.push(ApiRouteSegment {
			forward: true,
			reverse: !segment.unidirectional.is_some_and(identity),
			upper_limit: segment.upper_limit,
			lower_limit: segment.lower_limit,
			rnp: segment.rnp,
			conditional: segment.conditional,
		});

		if let Some(mut i) = tails.remove(&segment.end_point) {
			let Section::Section(mut next_section) = (loop {
				match sections.get_mut(&i).unwrap() {
					Section::Pointer(next) => i = *next,
					section => {
						break std::mem::replace(section, Section::Pointer(section_id))
					},
				}
			}) else {
				unreachable!()
			};

			if segment.end_point != next_section.points[0].point {
				next_section.reverse();
			}

			let Section::Section(section) = sections.get_mut(&section_id).unwrap()
			else {
				unreachable!()
			};

			section.points.append(&mut next_section.points);
			section.segments.append(&mut next_section.segments);
		} else {
			section.points.push(ApiRoutePoint {
				point: segment.end_point,
				report: segment.report_end.unwrap_or_default(),
			});

			tails.insert(segment.end_point, section_id);
		}
	}

	sections
		.into_values()
		.filter_map(|section| match section {
			Section::Section(section) => Some(section),
			Section::Pointer(_) => None,
		})
		.collect()
}
