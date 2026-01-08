use anyhow::{Result, anyhow, bail};
use postgis_diesel::types::{Point, Polygon};
use redpoint_aixm_schema::aixm::v5_1::{
	AirspaceLayerClassPropertyType, AirspaceType as Airspace,
	AirspaceVolumePropertyType, CodeAirspaceClassificationType,
	CodeAirspaceDependencyType, CodeAirspaceType,
};
use redpoint_data::model::{
	AirspaceClass, AirspaceType, Altitude, NewAirspace,
};
use redpoint_xsd::Inner;
use uuid::Uuid;

use super::{AutoId, Parse};
use crate::{Dependency, Feature, Id, InsertionContext, Unbox};

impl AutoId for Airspace {}

impl Dependency for Airspace {}

impl Feature for Airspace {
	type Residual = AirspaceResidual;

	async fn insert(
		mut self,
		ctx: &mut InsertionContext<'_, '_>,
	) -> Result<AirspaceResidual> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let mut id = self.id();
		let props = time_slice.0.unbox().airspace_property_group;

		let kind = props
			.local_type
			.unbox()
			.flatten()
			.and_then(|local_type| {
				Some(match local_type.as_str() {
					"AIAA" => AirspaceType::Aiaa,
					"ATZ" => AirspaceType::Atz,
					"FBZ" => AirspaceType::Fbz,
					"FRA" => AirspaceType::Fra,
					"FRZ" => AirspaceType::Frz,
					"LFZ" => AirspaceType::Lfz,
					"NPZ" => AirspaceType::Npz,
					"OFF-SHORE SAFETY AREAS" => AirspaceType::Osa,
					"REFUEL" => AirspaceType::Refuelling,
					"RMZ" => AirspaceType::Rmz,
					"RPZ" => AirspaceType::Rpz,
					"TMZ" => AirspaceType::Tmz,
					"TRA" => AirspaceType::Tra,
					"TRAG" => AirspaceType::TraG,
					_ => return None,
				})
			})
			.or(props._type.unbox().and_then(|kind| kind.parse()))
			.unwrap_or(AirspaceType::Other);
		let designator = props.designator.into_inner();
		let name = props.name.into_inner();
		let military = props
			.control_type
			.unbox()
			.and_then(|control| control.parse().flatten());

		let designator = designator.as_ref().map(|s| s.as_str());
		let name = name.as_ref().map(|s| s.as_str());

		let Volume {
			upper_limit,
			lower_limit,
			maximum_limit,
			minimum_limit,
			area,
		} = if props.geometry_component.len() == 1 {
			let mut components = props.geometry_component;
			components
				.pop()
				.unwrap()
				.ok_or(anyhow!("missing component"))?
				.airspace_geometry_component
				.unbox()
				.airspace_geometry_component_property_group
				.the_airspace_volume
				.unbox()
				.ok_or(anyhow!("missing volume"))?
				.insert(ctx)
				.await?
		} else {
			bail!("expected one geometry component for airspace")
		};

		let layers = if props.class.is_empty() {
			vec![Default::default()]
		} else {
			props
				.class
				.into_iter()
				.filter_map(std::convert::identity)
				.map(|class| class.parse())
				.collect()
		};

		let mut ids = Vec::new();

		for layer in layers {
			ids.push(
				NewAirspace {
					id: id.take(),
					kind,
					designator,
					name,
					military,
					upper_limit: layer.upper_limit.or(upper_limit),
					lower_limit: layer.lower_limit.or(lower_limit),
					maximum_limit,
					minimum_limit,
					conditional: None,
					class: layer.class,
					area: &area,
					source: ctx.source(),
				}
				.insert(ctx.conn())
				.await?
				.id,
			);
		}

		Ok(AirspaceResidual { ids, area })
	}
}

pub struct AirspaceResidual {
	#[allow(dead_code)]
	pub ids: Vec<Uuid>,
	pub area: Polygon<Point>,
}

impl Feature for AirspaceVolumePropertyType {
	type Residual = Volume;

	async fn insert(self, ctx: &mut InsertionContext<'_, '_>) -> Result<Volume> {
		let props = self
			.airspace_volume
			.unbox()
			.airspace_volume_property_group
			.unbox();

		let area =
			if let Some(dependency) = props.contributor_airspace.unbox().flatten() {
				let dependency = dependency
					.airspace_volume_dependency
					.unbox()
					.airspace_volume_dependency_property_group
					.unbox();

				if !matches!(
					*dependency.dependency,
					Some(Some(CodeAirspaceDependencyType::HorzProjection))
				) {
					bail!("unsupported airspace dependency type")
				}

				let id = dependency
					.the_airspace
					.unbox()
					.and_then(|parent| parent.association_attribute_group.id())
					.ok_or(anyhow!("missing airspace dependency"))?;

				ctx.insert::<Airspace>(id).await?.area.clone()
			} else if let Some(projection) =
				props.horizontal_projection.unbox().flatten()
			{
				projection.surface.unbox().insert(ctx).await?
			} else {
				bail!("missing airspace volume definition")
			};

		Ok(Volume {
			upper_limit: altitude!(props, upper_limit, upper_limit_reference),
			lower_limit: altitude!(props, lower_limit, lower_limit_reference),
			maximum_limit: altitude!(props, maximum_limit, maximum_limit_reference),
			minimum_limit: altitude!(props, minimum_limit, minimum_limit_reference),
			area,
		})
	}
}

pub struct Volume {
	upper_limit: Option<Altitude>,
	lower_limit: Option<Altitude>,
	maximum_limit: Option<Altitude>,
	minimum_limit: Option<Altitude>,
	area: Polygon<Point>,
}

impl Parse for AirspaceLayerClassPropertyType {
	type Output = AirspaceLayer;

	fn parse(self) -> AirspaceLayer {
		let mut props = self
			.airspace_layer_class
			.unbox()
			.airspace_layer_class_property_group;

		let (upper_limit, lower_limit) = props
			.associated_levels
			.pop()
			.flatten()
			.map(|layer| {
				layer
					.airspace_layer
					.unbox()
					.airspace_layer_property_group
					.unbox()
			})
			.map(|layer| {
				(
					altitude!(layer, upper_limit, upper_limit_reference),
					altitude!(layer, lower_limit, lower_limit_reference),
				)
			})
			.unwrap_or_default();

		AirspaceLayer {
			class: props
				.classification
				.unbox()
				.and_then(|class| class.parse().flatten()),
			upper_limit,
			lower_limit,
		}
	}
}

#[derive(Default)]
pub struct AirspaceLayer {
	pub class: Option<AirspaceClass>,
	pub upper_limit: Option<Altitude>,
	pub lower_limit: Option<Altitude>,
}

impl Parse for CodeAirspaceClassificationType {
	type Output = Option<AirspaceClass>;

	fn parse(self) -> Option<AirspaceClass> {
		Some(match self {
			Self::A => AirspaceClass::A,
			Self::B => AirspaceClass::B,
			Self::C => AirspaceClass::C,
			Self::D => AirspaceClass::D,
			Self::E => AirspaceClass::E,
			Self::F => AirspaceClass::F,
			Self::G => AirspaceClass::G,
			_ => return None,
		})
	}
}

impl Parse for CodeAirspaceType {
	type Output = AirspaceType;

	fn parse(self) -> AirspaceType {
		match self {
			Self::Adiz => AirspaceType::Adiz,
			Self::Adv => AirspaceType::Sector,
			Self::Asr => AirspaceType::Asr,
			Self::Atz | Self::AtzP => AirspaceType::Atz,
			Self::Awy => AirspaceType::Cta,
			Self::Cba => AirspaceType::Cba,
			Self::Cta | Self::CtaP => AirspaceType::Cta,
			Self::Ctr | Self::CtrP => AirspaceType::Ctr,
			Self::D => AirspaceType::Danger,
			Self::DOther => AirspaceType::Dangerous,
			Self::Fir | Self::FirP => AirspaceType::Fir,
			Self::Htz => AirspaceType::Atz,
			Self::Mtr => AirspaceType::Cta,
			Self::NoFir => AirspaceType::Fir,
			Self::Oca | Self::OcaP => AirspaceType::Oca,
			Self::Ota => AirspaceType::Ota,
			Self::P => AirspaceType::Prohibited,
			Self::Protect => AirspaceType::Restricted,
			Self::R => AirspaceType::Restricted,
			Self::Ras => AirspaceType::Restricted,
			Self::Rca => AirspaceType::Rca,
			Self::Sector | Self::SectorC => AirspaceType::Sector,
			Self::Tma | Self::TmaP => AirspaceType::Tma,
			Self::Tra => AirspaceType::Tra,
			Self::Tsa => AirspaceType::Tsa,
			Self::Uadv => AirspaceType::Sector,
			Self::Uir | Self::UirP => AirspaceType::Uir,
			Self::Uta | Self::UtaP => AirspaceType::Uta,
			Self::W => AirspaceType::Danger,
			_ => AirspaceType::Other,
		}
	}
}
