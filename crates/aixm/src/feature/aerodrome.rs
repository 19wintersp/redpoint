use anyhow::{Result, anyhow, bail};
use postgis_diesel::types::{LineString, Point};
use redpoint_aixm_schema::aixm::v5_1::{
	AirportHeliportType as AirportHeliport, CodeAirportHeliportType,
	RunwayCentrelinePointType as RunwayCentrelinePoint,
	RunwayDirectionType as RunwayDirection, RunwayType as Runway,
};
use redpoint_data::model::{AerodromeType, NewAerodrome, NewRunway};
use redpoint_xsd::Inner;
use uuid::Uuid;

use super::{AutoId, Parse};
use crate::{Dependency, Feature, Id, InsertionContext, Unbox};

impl AutoId for AirportHeliport {}

impl Dependency for AirportHeliport {}

impl Feature for AirportHeliport {
	type Residual = ();

	async fn insert(mut self, ctx: &mut InsertionContext<'_, '_>) -> Result<()> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let props = time_slice.0.unbox().airport_heliport_property_group;

		NewAerodrome {
			id: self.id(),
			icao: props
				.location_indicator_icao
				.into_inner()
				.as_ref()
				.map(|s| s.as_str()),
			iata: props
				.designator_iata
				.into_inner()
				.as_ref()
				.map(|s| s.as_str()),
			name: props.name.into_inner().as_ref().map(|s| s.as_str()),
			kind: props
				._type
				.into_inner()
				.parse()
				.unwrap_or(AerodromeType::Other),
			private: props.private_use.into_inner().parse().flatten(),
			military: props.control_type.into_inner().parse().flatten(),
			elevation: props
				.field_elevation
				.unbox()
				.and_then(|elevation| elevation.parse().transpose().ok())
				.flatten(),
			abandoned: props.abandoned.into_inner().parse().flatten(),
			arp: props
				.arp
				.and_then(|arp| arp.parse())
				.ok_or(anyhow!("missing arp"))??,
			source: ctx.source(),
		}
		.insert(ctx.conn())
		.await?;

		Ok(())
	}
}

impl AutoId for Runway {}

impl Dependency for Runway {}

impl Feature for Runway {
	type Residual = ();

	async fn insert(mut self, ctx: &mut InsertionContext<'_, '_>) -> Result<()> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let props = time_slice.0.unbox().runway_property_group;

		if props
			.designator
			.inner_ref()
			.map(|s| s == "FATO")
			.unwrap_or_default()
		{
			return Ok(())
		}

		let aerodrome = props
			.associated_airport_heliport
			.unbox()
			.flatten()
			.and_then(|aerodrome| aerodrome.association_attribute_group.id());
		if let Some(aerodrome) = aerodrome {
			ctx.try_insert(aerodrome).await?;
		}

		let length = props.nominal_length.unbox().flatten().parse().transpose()?;
		let width = props.nominal_width.unbox().flatten().parse().transpose()?;

		let directions = ctx
			.dependencies::<RunwayDirection>()
			.filter_map(|opt| opt.as_ref())
			.collect::<Vec<_>>();
		if directions.len() != 2 {
			tracing::warn!(
				"found {} directions for runway {:?}",
				directions.len(),
				self.id(),
			);
			return Ok(());
		}

		let mut line = LineString {
			points: directions
				.iter()
				.map(|direction| direction.threshold)
				.collect::<Vec<_>>(),
			srid: None,
		};

		for direction in directions {
			NewRunway {
				id: direction.id,
				aerodrome,
				designator: &direction.designator,
				bearing: direction.bearing,
				length,
				width,
				centreline: &line,
				source: ctx.source(),
			}
			.insert(ctx.conn())
			.await?;

			line.points.reverse();
		}

		Ok(())
	}
}

impl AutoId for RunwayCentrelinePoint {}

impl Dependency for RunwayCentrelinePoint {
	fn dependents(&self) -> Vec<Uuid> {
		self
			.time_slice
			.last()
			.and_then(|time_slice| {
				time_slice
					.0
					.runway_centreline_point_property_group
					.on_runway
					.as_ref()
					.as_ref()
			})
			.and_then(|runway| runway.as_ref())
			.and_then(|runway| runway.association_attribute_group.id())
			.into_iter()
			.collect()
	}
}

impl Feature for RunwayCentrelinePoint {
	type Residual = Option<RunwayCentrelinePointResidual>;

	async fn insert(
		mut self,
		_: &mut InsertionContext<'_, '_>,
	) -> Result<Option<RunwayCentrelinePointResidual>> {
		let dependents = self.dependents();

		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let Some(point) = time_slice
			.0
			.unbox()
			.runway_centreline_point_property_group
			.location
			.unbox()
			.flatten()
		else {
			return Ok(None);
		};

		Ok(Some(RunwayCentrelinePointResidual {
			runway: *dependents.first().ok_or(anyhow!("missing runway"))?,
			point: point.parse()?,
		}))
	}
}

pub struct RunwayCentrelinePointResidual {
	pub runway: Uuid,
	point: Point,
}

impl AutoId for RunwayDirection {}

impl Dependency for RunwayDirection {
	fn dependents(&self) -> Vec<Uuid> {
		self
			.time_slice
			.last()
			.and_then(|time_slice| {
				time_slice
					.0
					.runway_direction_property_group
					.used_runway
					.as_ref()
					.as_ref()
			})
			.and_then(|runway| runway.as_ref())
			.and_then(|runway| runway.association_attribute_group.id())
			.into_iter()
			.collect()
	}
}

impl Feature for RunwayDirection {
	type Residual = Option<RunwayDirectionResidual>;

	async fn insert(
		mut self,
		ctx: &mut InsertionContext<'_, '_>,
	) -> Result<Option<RunwayDirectionResidual>> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let Some(point) = ctx
			.dependencies::<RunwayCentrelinePoint>()
			.filter_map(|opt| opt.as_ref())
			.next()
		else {
			return Ok(None);
		};

		let props = time_slice.0.unbox().runway_direction_property_group;

		Ok(Some(RunwayDirectionResidual {
			id: self.id(),
			threshold: point.point,
			designator: props
				.designator
				.into_inner()
				.ok_or(anyhow!("missing designator"))?,
			bearing: props
				.true_bearing
				.into_inner()
				.map(|bearing| bearing as f32),
		}))
	}
}

pub struct RunwayDirectionResidual {
	id: Option<Uuid>,
	threshold: Point,
	designator: String,
	bearing: Option<f32>,
}

impl Parse for CodeAirportHeliportType {
	type Output = AerodromeType;

	fn parse(self) -> AerodromeType {
		match self {
			Self::Ad => AerodromeType::Ad,
			Self::Ah => AerodromeType::Ah,
			Self::Hp => AerodromeType::Hp,
			Self::Ls => AerodromeType::Ls,
			_ => AerodromeType::Other,
		}
	}
}
