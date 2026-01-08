use anyhow::{Result, anyhow, bail};
use redpoint_aixm_schema::aixm::v5_1::holding_pattern_property_group::Type2 as Length;
use redpoint_aixm_schema::aixm::v5_1::{
	CodeDirectionTurnType, HoldingPatternDistancePropertyType,
	HoldingPatternDurationPropertyType, HoldingPatternType as HoldingPattern,
	UomDurationType, ValDurationType,
};
use redpoint_data::model::{Distance, NewHold, TurnDirection};
use redpoint_xsd::Inner;

use super::{AutoId, Parse};
use crate::{Dependency, Feature, Id, InsertionContext, Unbox};

impl AutoId for HoldingPattern {}

impl Dependency for HoldingPattern {}

impl Feature for HoldingPattern {
	type Residual = ();

	async fn insert(mut self, ctx: &mut InsertionContext<'_, '_>) -> Result<()> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let props = time_slice.0.unbox().holding_pattern_property_group;

		let (length_distance, length_time) = match props.value2.unbox() {
			Length::OutboundLegSpanEndTime(time) => {
				(None, time.unbox().parse().transpose()?)
			},
			Length::OutboundLegSpanEndDistance(dist) => {
				(dist.unbox().parse().transpose()?, None)
			},
			_ => (None, None),
		};

		NewHold {
			id: self.id(),
			point: props
				.holding_point
				.unbox()
				.flatten()
				.ok_or(anyhow!("missing holding fix"))?
				.insert(ctx)
				.await?
				.id,
			inbound_course: props
				.inbound_course
				.into_inner()
				.ok_or(anyhow!("missing inbound course"))? as f32,
			turn_direction: props
				.turn_direction
				.into_inner()
				.parse()
				.unwrap_or(TurnDirection::Other),
			length_distance,
			length_time,
			upper_limit: altitude!(props, upper_limit, upper_limit_reference),
			lower_limit: altitude!(props, lower_limit, lower_limit_reference),
			speed_limit: props
				.speed_limit
				.unbox()
				.and_then(|speed| speed.parse())
				.transpose()?,
			instruction: props.instruction.inner_ref().map(|s| s.as_str()),
			source: ctx.source(),
		}
		.insert(ctx.conn())
		.await?;

		Ok(())
	}
}

impl Parse for CodeDirectionTurnType {
	type Output = TurnDirection;

	fn parse(self) -> TurnDirection {
		match self {
			Self::Left => TurnDirection::Left,
			Self::Right => TurnDirection::Right,
			_ => TurnDirection::Other,
		}
	}
}

impl Parse for HoldingPatternDurationPropertyType {
	type Output = Result<f32>;

	fn parse(self) -> Result<f32> {
		self
			.holding_pattern_duration
			.unbox()
			.holding_pattern_duration_property_group
			.unbox()
			.duration
			.unbox()
			.flatten()
			.parse()
			.ok_or(anyhow!("missing duration"))
			.flatten()
	}
}

impl Parse for HoldingPatternDistancePropertyType {
	type Output = Result<Distance>;

	fn parse(self) -> Result<Distance> {
		self
			.holding_pattern_distance
			.unbox()
			.holding_pattern_distance_property_group
			.unbox()
			.length
			.unbox()
			.flatten()
			.parse()
			.ok_or(anyhow!("missing distance"))
			.flatten()
	}
}

impl Parse for ValDurationType {
	type Output = Result<f32>;

	fn parse(self) -> Result<f32> {
		let conv = self.uom.0.parse().flatten().ok_or(anyhow!("missing uom"))?;

		Ok(self.content as f32 * conv)
	}
}

impl Parse for UomDurationType {
	type Output = Option<f32>;

	fn parse(self) -> Option<f32> {
		Some(match self {
			Self::Hr => 60.0,
			Self::Min => 1.0,
			Self::Sec => 1.0 / 60.0,
			_ => return None,
		})
	}
}
