use std::borrow::Cow;

use anyhow::{Result, anyhow, bail};
use redpoint_aixm_schema::aixm::v5_1::segment_point_property_group::Type2 as SegmentPointType;
use redpoint_aixm_schema::aixm::v5_1::{
	AbstractSegmentPoint, AeronauticalGroundLightType as AeronauticalGroundLight,
	CodeAtcReportingType, CodeGroundLightingType,
	DesignatedPointType as DesignatedPoint, EnRouteSegmentPointPropertyType,
	RunwayCentrelinePointType, SegmentPointPropertyGroup,
	SegmentPointPropertyType, TerminalSegmentPointPropertyType,
};
use redpoint_data::model::{
	InstrumentPoint, NewInstrumentPoint, NewVisualPoint, VisualPointType,
};
use redpoint_xsd::Inner;
use uuid::Uuid;

use super::{AutoId, Parse};
use crate::{Dependency, Feature, Id, InsertionContext, Unbox};

impl AutoId for DesignatedPoint {}

impl Dependency for DesignatedPoint {}

impl Feature for DesignatedPoint {
	type Residual = ();

	async fn insert(mut self, ctx: &mut InsertionContext<'_, '_>) -> Result<()> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let id = self.id();
		let props = time_slice.0.unbox().designated_point_property_group;

		let designator = props
			.designator
			.into_inner()
			.ok_or(anyhow!("missing designator"))?;
		let location = props
			.location
			.and_then(|location| location.parse())
			.transpose()?
			.ok_or(anyhow!("missing location"))?;

		if designator.trim_end_matches(|c: char| c.is_ascii_digit()) == "VP" {
			NewVisualPoint {
				id,
				name: props
					.name
					.into_inner()
					.ok_or(anyhow!("missing name"))?
					.as_str(),
				description: Some(&designator),
				kind: VisualPointType::Vrp,
				location,
				source: ctx.source(),
			}
			.insert(ctx.conn())
			.await?;
		} else {
			NewInstrumentPoint {
				id,
				designator: designator.as_str(),
				designated: !designator.contains(|c: char| !c.is_ascii_uppercase()),
				aerodrome: None,
				threshold: None,
				navaid: None,
				location,
				source: ctx.source(),
			}
			.insert(ctx.conn())
			.await?;
		}

		Ok(())
	}
}

impl AutoId for AeronauticalGroundLight {}

impl Dependency for AeronauticalGroundLight {}

impl Feature for AeronauticalGroundLight {
	type Residual = ();

	async fn insert(mut self, ctx: &mut InsertionContext<'_, '_>) -> Result<()> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let props = time_slice
			.0
			.unbox()
			.aeronautical_ground_light_property_group;

		let kind = props._type.into_inner().map(|kind| kind.parse());
		let colour = props.colour.into_inner().map(|colour| colour.to_string());
		let flashing = props
			.flashing
			.into_inner()
			.and_then(|flashing| flashing.parse())
			.map(|flashing| if flashing { "FLASHING" } else { "STEADY" });

		let description =
			[kind, colour.map(Cow::Owned), flashing.map(Cow::Borrowed)]
				.into_iter()
				.filter_map(std::convert::identity)
				.collect::<Vec<_>>();

		NewVisualPoint {
			id: self.id(),
			name: props
				.name
				.inner_ref()
				.map(|s| s.as_str())
				.unwrap_or("LIGHT"),
			description: (description.len() > 0).then_some(&description.join(", ")),
			kind: VisualPointType::Light,
			location: props
				.location
				.and_then(|location| location.parse())
				.transpose()?
				.ok_or(anyhow!("missing location"))?,
			source: ctx.source(),
		}
		.insert(ctx.conn())
		.await?;

		Ok(())
	}
}

impl Feature for SegmentPointPropertyType {
	type Residual = SegmentPointResidual;

	async fn insert(
		self,
		ctx: &mut InsertionContext<'_, '_>,
	) -> Result<SegmentPointResidual> {
		match self.abstract_segment_point.unbox() {
			AbstractSegmentPoint::EnRouteSegmentPoint(point) => {
				point.segment_point_property_group.unbox().insert(ctx).await
			},
			AbstractSegmentPoint::TerminalSegmentPoint(point) => {
				point.segment_point_property_group.unbox().insert(ctx).await
			},
			_ => bail!("unimplemented segment point type"),
		}
	}
}

impl Feature for EnRouteSegmentPointPropertyType {
	type Residual = SegmentPointResidual;

	async fn insert(
		self,
		ctx: &mut InsertionContext<'_, '_>,
	) -> Result<SegmentPointResidual> {
		self
			.en_route_segment_point
			.unbox()
			.segment_point_property_group
			.unbox()
			.insert(ctx)
			.await
	}
}

impl Feature for TerminalSegmentPointPropertyType {
	type Residual = SegmentPointResidual;

	async fn insert(
		self,
		ctx: &mut InsertionContext<'_, '_>,
	) -> Result<SegmentPointResidual> {
		self
			.terminal_segment_point
			.unbox()
			.segment_point_property_group
			.unbox()
			.insert(ctx)
			.await
	}
}

impl Feature for SegmentPointPropertyGroup {
	type Residual = SegmentPointResidual;

	async fn insert(
		self,
		ctx: &mut InsertionContext<'_, '_>,
	) -> Result<SegmentPointResidual> {
		macro_rules! id {
			( $of:expr ) => {
				$of
					.unbox()
					.unwrap()
					.association_attribute_group
					.id()
					.ok_or(anyhow!("missing id"))?
			};
		}

		let id = match self.value2.unbox() {
			// these variants are safe to unwrap as they cannot parse if not present
			SegmentPointType::PointChoiceFixDesignatedPoint(point) => {
				let id = id!(point);
				ctx.try_insert(id).await?;
				id
			},
			SegmentPointType::PointChoiceNavaidSystem(point) => {
				let id = id!(point);
				ctx.try_insert(id).await?;
				InstrumentPoint::upsert_navaid(id, ctx.conn()).await?.id
			},
			SegmentPointType::PointChoiceRunwayPoint(point) => {
				InstrumentPoint::upsert_threshold(
					ctx
						.insert::<RunwayCentrelinePointType>(id!(point))
						.await?
						.as_ref()
						.map(|residual| residual.runway)
						.ok_or(anyhow!("expected runway threshold"))?,
					ctx.conn(),
				)
				.await?
				.id
			},
			SegmentPointType::PointChoiceAirportReferencePoint(point) => {
				let id = id!(point);
				ctx.try_insert(id).await?;
				InstrumentPoint::upsert_aerodrome(id, ctx.conn()).await?.id
			},
			SegmentPointType::PointChoicePosition(point) => {
				NewInstrumentPoint {
					id: None,
					designator: "",
					designated: false,
					aerodrome: None,
					threshold: None,
					navaid: None,
					location: point.unbox().unwrap().point.parse()?,
					source: ctx.source(),
				}
				.insert(ctx.conn())
				.await?
				.id
			},
			SegmentPointType::None => bail!("missing segment point definition"),
			_ => bail!("segment point type not implemented"),
		};

		Ok(SegmentPointResidual {
			id,
			report: matches!(
				self.reporting_atc.as_ref(),
				Some(Some(CodeAtcReportingType::Compulsory))
			),
		})
	}
}

pub struct SegmentPointResidual {
	pub id: Uuid,
	pub report: bool,
}

impl Parse for CodeGroundLightingType {
	type Output = Cow<'static, str>;

	fn parse(self) -> Cow<'static, str> {
		Cow::Borrowed(match self {
			Self::Abn => "AERODROME BCN",
			Self::Bcn => "BCN",
			Self::HazBcn => "HAZARD BCN",
			Self::HelBcn => "HELIPORT BCN",
			Self::Ibn => "IDENTIFICATION BCN",
			Self::MarBcn => "MARINE BCN",
			Self::RspBcn => "RESPONDER BCN",
			Self::TwrBcn => "CTL TWR BCN",
			Self::String(other) => return Cow::Owned(other),
		})
	}
}
