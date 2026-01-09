use anyhow::{Result, bail};
use postgis_diesel::types::Point;
use redpoint_aixm_schema::aixm::v5_1::VerticalStructureType as VerticalStructure;
use redpoint_aixm_schema::aixm::v5_1::vertical_structure_part_property_group::Type2::HorizontalProjectionLocation;
use redpoint_data::model::NewObstacle;
use redpoint_xsd::Inner;

use super::{AutoId, Parse};
use crate::{Dependency, Feature, Id, InsertionContext, Unbox};

impl AutoId for VerticalStructure {}

impl Dependency for VerticalStructure {}

impl Feature for VerticalStructure {
	type Residual = ();

	async fn insert(mut self, ctx: &mut InsertionContext<'_, '_>) -> Result<()> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let props = time_slice.0.unbox().vertical_structure_property_group;

		let kind = props._type.inner_ref().map(|kind| kind.to_string());

		let mut obstacle = NewObstacle {
			id: self.id(),
			designator: props.name.inner_ref().map(|s| s.as_str()),
			kind: kind.as_ref().map(|s| s.as_str()),
			lighted: props.lighted.into_inner().parse().flatten(),
			multiple: props.group.into_inner().parse().flatten(),
			elevation: None,
			location: Point::new(0.0, 0.0, None),
			source: ctx.source(),
		};

		for part in props.part.into_iter().filter_map(std::convert::identity) {
			let props = part
				.vertical_structure_part
				.vertical_structure_part_property_group;

			let HorizontalProjectionLocation(location) = props.value2.unbox() else {
				tracing::warn!("skipping unsupported obstacle part projection");
				continue
			};

			let Some(location) = location.unbox() else {
				continue
			};

			obstacle.elevation = location
				.elevated_point
				.elevated_point_property_group
				.elevation
				.parse()
				.flatten()
				.transpose()?;
			obstacle.location = location.elevated_point.point_type.parse()?;

			obstacle.insert(ctx.conn()).await?;
			obstacle.id.take();
		}

		Ok(())
	}
}
