use std::fmt::Display;

use anyhow::{Result, anyhow, bail};
use redpoint_aixm_schema::aixm::v5_1::{
	CodeDirectionType, CodeRouteAvailabilityType, CodeRouteType,
	RouteAvailabilityPropertyType, RouteSegmentType as RouteSegment,
	RouteType as Route,
};
use redpoint_data::model::{NewRoute, NewRouteSegment, RouteType};
use redpoint_xsd::Inner;

use super::{AutoId, Parse};
use crate::{Dependency, Feature, Id, InsertionContext, Unbox};

impl AutoId for Route {}

impl Dependency for Route {}

impl Feature for Route {
	type Residual = ();

	async fn insert(mut self, ctx: &mut InsertionContext<'_, '_>) -> Result<()> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let props = time_slice.0.unbox().route_property_group;

		fn designator_part<I: Display, T: Inner<Inner = I>>(part: T) -> String {
			part
				.into_inner()
				.map(|part| part.to_string())
				.unwrap_or_default()
		}

		NewRoute {
			id: self.id(),
			kind: props
				._type
				.into_inner()
				.parse()
				.ok_or(anyhow!("missing type"))?,
			designator: &format!(
				"{}{}{}{}",
				designator_part(props.designator_prefix),
				designator_part(props.designator_second_letter),
				designator_part(props.designator_number),
				designator_part(props.multiple_identifier),
			),
			military: props.military_use.into_inner().parse().flatten(),
			source: ctx.source(),
		}
		.insert(ctx.conn())
		.await?;

		Ok(())
	}
}

impl AutoId for RouteSegment {}

impl Dependency for RouteSegment {}

impl Feature for RouteSegment {
	type Residual = ();

	async fn insert(mut self, ctx: &mut InsertionContext<'_, '_>) -> Result<()> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let props = time_slice.0.unbox().route_segment_property_group;

		let route = props
			.route_formed
			.unbox()
			.flatten()
			.and_then(|route| route.association_attribute_group.id())
			.ok_or(anyhow!("missing route formed"))?;
		ctx.try_insert(route).await?;

		let mut start = props
			.start
			.unbox()
			.flatten()
			.ok_or(anyhow!("missing start"))?
			.insert(ctx)
			.await?;
		let mut end = props
			.end
			.unbox()
			.flatten()
			.ok_or(anyhow!("missing end"))?
			.insert(ctx)
			.await?;

		let (avail_fwd, avail_rev) = props
			.availability
			.into_iter()
			.flatten()
			.map(|availability| availability.parse())
			.reduce(|a, b| (a.0 || b.0, a.1 || b.1))
			.unwrap_or((true, true));
		if avail_rev && !avail_fwd {
			std::mem::swap(&mut start, &mut end);
		}

		NewRouteSegment {
			id: self.id(),
			route,
			upper_limit: altitude!(props, upper_limit, upper_limit_reference),
			lower_limit: altitude!(props, lower_limit, lower_limit_reference),
			rnp: props
				.required_navigation_performance
				.into_inner()
				.map(|rnp| rnp as f32),
			conditional: None,
			start_point: start.id,
			end_point: end.id,
			report_start: Some(start.report),
			report_end: Some(end.report),
			unidirectional: Some(avail_fwd != avail_rev),
			centreline: &props
				.curve_extent
				.unbox()
				.flatten()
				.ok_or(anyhow!("missing curve extent"))?
				.curve
				.unbox()
				.insert(ctx)
				.await?,
		}
		.insert(ctx.conn())
		.await?;

		Ok(())
	}
}

impl Parse for CodeRouteType {
	type Output = RouteType;

	fn parse(self) -> RouteType {
		match self {
			Self::Ats => RouteType::Ats,
			Self::Nat => RouteType::Nat,
			_ => RouteType::Other,
		}
	}
}

impl Parse for RouteAvailabilityPropertyType {
	type Output = (bool, bool);

	fn parse(self) -> (bool, bool) {
		let props = self
			.route_availability
			.unbox()
			.route_availability_property_group;

		if let (
			Some(Some(
				CodeRouteAvailabilityType::Open | CodeRouteAvailabilityType::Cond,
			)),
			Some(Some(direction)),
		) = (props.status.as_ref(), props.direction.as_ref())
		{
			match direction {
				CodeDirectionType::Backward => (false, true),
				CodeDirectionType::Both => (true, true),
				CodeDirectionType::Forward => (true, false),
				_ => (false, false),
			}
		} else {
			(false, false)
		}
	}
}
