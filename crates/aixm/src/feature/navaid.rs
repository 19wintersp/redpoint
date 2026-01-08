use anyhow::{Result, anyhow, bail};
use redpoint_aixm_schema::aixm::v5_1::{
	AbstractNavaidEquipment, AbstractNavaidEquipmentType,
	NavaidEquipmentPropertyGroup, NavaidType as Navaid,
};
use redpoint_data::model::{
	Distance, NavaidSystemComponent, NavaidType, NewNavaid, NewNavaidSystem,
};
use redpoint_xsd::Inner;
use uuid::Uuid;

use super::{AutoId, Parse};
use crate::{Dependency, Feature, Id, InsertionContext, Unbox};

impl AutoId for Navaid {}

impl Dependency for Navaid {}

impl Feature for Navaid {
	type Residual = ();

	async fn insert(mut self, ctx: &mut InsertionContext<'_, '_>) -> Result<()> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let props = time_slice.0.unbox().navaid_property_group;

		let system = NewNavaidSystem {
			id: self.id(),
			designator: props
				.designator
				.into_inner()
				.ok_or(anyhow!("missing designator"))?
				.as_str(),
			name: props.name.into_inner().as_ref().map(|s| s.as_str()),
			location: props
				.location
				.and_then(|location| location.parse())
				.transpose()?,
			source: ctx.source(),
		}
		.insert(ctx.conn())
		.await?;

		for component in props.navaid_equipment {
			if let Some(id) = component
				.and_then(|component| {
					component
						.navaid_component
						.unbox()
						.navaid_component_property_group
						.unbox()
						.the_navaid_equipment
						.unbox()
				})
				.and_then(|component| component.association_attribute_group.id())
			{
				if ctx.try_insert(id).await.is_ok() {
					NavaidSystemComponent {
						system: system.id,
						navaid: id,
					}
					.insert(ctx.conn())
					.await?;
				}
			}
		}

		Ok(())
	}
}

impl Id for AbstractNavaidEquipment {
	fn id(&self) -> Option<Uuid> {
		use redpoint_aixm_schema::aixm::v5_1::{
			DmeType, GlidepathType, LocalizerType, NdbType, VorType,
		};

		match self {
			Self::Dme(DmeType {
				abstract_navaid_equipment_type,
				..
			})
			| Self::Glidepath(GlidepathType {
				abstract_navaid_equipment_type,
				..
			})
			| Self::Localizer(LocalizerType {
				abstract_navaid_equipment_type,
				..
			})
			| Self::Ndb(NdbType {
				abstract_navaid_equipment_type,
				..
			})
			| Self::Vor(VorType {
				abstract_navaid_equipment_type,
				..
			}) => abstract_navaid_equipment_type
				.0
				.abstract_aixm_feature_base_type
				.id(),
			_ => None,
		}
	}
}

impl Dependency for AbstractNavaidEquipment {}

impl Feature for AbstractNavaidEquipment {
	type Residual = ();

	async fn insert(self, ctx: &mut InsertionContext<'_, '_>) -> Result<()> {
		struct NavaidData {
			header: AbstractNavaidEquipmentType,
			kind: NavaidType,
			channel: Option<String>,
			angle: Option<f32>,
			distance: Option<Distance>,
			base: Option<NavaidEquipmentPropertyGroup>,
		}

		fn normalise_two_dp(frequency: f64) -> String {
			// deal with floating-point rounding issues
			let mut frequency = (frequency + 0.001).to_string();
			frequency.truncate(6);
			frequency
		}

		let navaid = match self {
			Self::Dme(mut navaid) => {
				let Some(time_slice) = navaid.time_slice.pop() else {
					bail!("missing time slice")
				};

				let props = time_slice.0.unbox().dme_property_group;

				NavaidData {
					header: navaid.abstract_navaid_equipment_type.unbox(),
					kind: NavaidType::Dme,
					channel: props
						.channel
						.into_inner()
						.map(|channel| channel.to_string()),
					angle: None,
					distance: props
						.displace
						.and_then(|displace| displace.parse())
						.transpose()?,
					base: *props.navaid_equipment_property_group,
				}
			},
			Self::Glidepath(mut navaid) => {
				let Some(time_slice) = navaid.time_slice.pop() else {
					bail!("missing time slice")
				};

				let props = time_slice.0.unbox().glidepath_property_group;

				NavaidData {
					header: navaid.abstract_navaid_equipment_type.unbox(),
					kind: NavaidType::Glidepath,
					channel: props.frequency.into_inner().map(normalise_two_dp),
					angle: props.slope.into_inner().map(|angle| angle as f32),
					distance: props.rdh.and_then(|rdh| rdh.parse()).transpose()?,
					base: *props.navaid_equipment_property_group,
				}
			},
			Self::Localizer(mut navaid) => {
				let Some(time_slice) = navaid.time_slice.pop() else {
					bail!("missing time slice")
				};

				let props = time_slice.0.unbox().localizer_property_group;

				NavaidData {
					header: navaid.abstract_navaid_equipment_type.unbox(),
					kind: NavaidType::Localiser,
					channel: props.frequency.into_inner().map(normalise_two_dp),
					angle: props.true_bearing.into_inner().map(|angle| angle as f32),
					distance: None,
					base: *props.navaid_equipment_property_group,
				}
			},
			Self::Ndb(mut navaid) => {
				let Some(time_slice) = navaid.time_slice.pop() else {
					bail!("missing time slice")
				};

				let props = time_slice.0.unbox().ndb_property_group;

				NavaidData {
					header: navaid.abstract_navaid_equipment_type.unbox(),
					kind: NavaidType::Ndb,
					channel: props.frequency.into_inner().map(|freq| freq.to_string()),
					angle: None,
					distance: None,
					base: *props.navaid_equipment_property_group,
				}
			},
			Self::Vor(mut navaid) => {
				let Some(time_slice) = navaid.time_slice.pop() else {
					bail!("missing time slice")
				};

				let props = time_slice.0.unbox().vor_property_group;

				NavaidData {
					header: navaid.abstract_navaid_equipment_type.unbox(),
					kind: NavaidType::Vor,
					channel: props.frequency.into_inner().map(normalise_two_dp),
					angle: props.declination.into_inner().map(|angle| angle as f32),
					distance: None,
					base: *props.navaid_equipment_property_group,
				}
			},
			_ => bail!("navaid type not implemented"),
		};

		let id = navaid.header.0.abstract_aixm_feature_base_type.id();
		let props = navaid.base.ok_or(anyhow!("missing navaid information"))?;

		NewNavaid {
			id,
			kind: navaid.kind,
			channel: navaid.channel.as_ref().map(|s| s.as_str()),
			angle: navaid.angle,
			distance: navaid.distance,
			location: props
				.location
				.and_then(|arp| arp.parse())
				.ok_or(anyhow!("missing location"))??,
			designator: props.designator.into_inner().as_ref().map(|s| s.as_str()),
			source: ctx.source(),
		}
		.insert(ctx.conn())
		.await?;

		Ok(())
	}
}
