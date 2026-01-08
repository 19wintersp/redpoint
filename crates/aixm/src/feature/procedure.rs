use anyhow::{Result, anyhow, bail};
use postgis_diesel::types::LineString;
use redpoint_aixm_schema::aixm::v5_1::{
	AbstractProcedure, CodeProcedurePhaseType,
	InstrumentApproachProcedureType as InstrumentApproachProcedure,
	LandingTakeoffAreaCollectionPropertyType, ProcedurePropertyGroup,
	StandardInstrumentArrivalType as StandardInstrumentArrival,
	StandardInstrumentDepartureType as StandardInstrumentDeparture,
};
use redpoint_data::model::{
	NewProcedure, NewProcedureTransition, ProcedureRunway, ProcedureType,
	TransitionType,
};
use redpoint_xsd::{Extends, Inner};
use uuid::Uuid;

use super::Parse;
use crate::{Dependency, Feature, Id, InsertionContext, Unbox};

impl Id for AbstractProcedure {
	fn id(&self) -> Option<Uuid> {
		let base = match self {
			Self::InstrumentApproachProcedure(inner) => inner.inner_ref()?.base_ref(),
			Self::StandardInstrumentDeparture(inner) => inner.inner_ref()?.base_ref(),
			Self::StandardInstrumentArrival(inner) => inner.inner_ref()?.base_ref(),
		};
		base.0.abstract_aixm_feature_base_type.id()
	}
}

impl Dependency for AbstractProcedure {}

impl Feature for AbstractProcedure {
	type Residual = ();

	async fn insert(self, ctx: &mut InsertionContext<'_, '_>) -> Result<()> {
		let id = self.id();
		let ProcedureResidual {
			props: Some(props),
			kind,
			designator,
			runways,
		} = match self {
			Self::InstrumentApproachProcedure(inner) => inner.insert(ctx).await,
			Self::StandardInstrumentDeparture(inner) => inner.insert(ctx).await,
			Self::StandardInstrumentArrival(inner) => inner.insert(ctx).await,
		}?
		else {
			bail!("missing properties")
		};

		let Ok([aerodrome]): Result<[_; 1], _> = props.airport_heliport.try_into()
		else {
			bail!("expected one associated aerodrome")
		};

		let aerodrome = aerodrome
			.and_then(|aerodrome| aerodrome.association_attribute_group.id())
			.ok_or(anyhow!("missing aerodrome"))?;
		ctx.try_insert(aerodrome).await?;

		let id = NewProcedure {
			id,
			designator: &designator,
			kind,
			instruction: props.instruction.inner_ref().map(String::as_str),
			rnp: None,
			aerodrome,
			source: ctx.source(),
		}
		.insert(ctx.conn())
		.await?
		.id;

		if let Some(runways) = runways {
			for runway in runways
				.landing_takeoff_area_collection
				.unbox()
				.landing_takeoff_area_collection_property_group
				.runway
				.into_iter()
				.filter_map(std::convert::identity)
				.filter_map(|runway| runway.association_attribute_group.id())
			{
				ctx.try_insert(runway).await?;
				ProcedureRunway {
					procedure: id,
					runway,
				}
				.insert(ctx.conn())
				.await?;
			}
		}

		for transition in props
			.flight_transition
			.into_iter()
			.filter_map(std::convert::identity)
		{
			let props = transition
				.procedure_transition
				.unbox()
				.procedure_transition_property_group
				.unbox();

			let centreline =
				if let Some(centreline) = props.trajectory.unbox().flatten() {
					centreline.curve.unbox().insert(ctx).await?
				} else {
					LineString::new(None)
				};

			NewProcedureTransition {
				id: None,
				procedure: id,
				designator: props.transition_id.inner_ref().map(String::as_str),
				kind: props
					._type
					.into_inner()
					.ok_or(anyhow!("missing transition type"))?
					.parse(),
				instruction: props.instruction.inner_ref().map(String::as_str),
				centreline: &centreline,
			}
			.insert(ctx.conn())
			.await?;
		}

		Ok(())
	}
}

pub struct ProcedureResidual {
	props: Option<ProcedurePropertyGroup>,
	kind: ProcedureType,
	designator: String,
	runways: Option<LandingTakeoffAreaCollectionPropertyType>,
}

impl Feature for InstrumentApproachProcedure {
	type Residual = ProcedureResidual;

	async fn insert(
		mut self,
		_: &mut InsertionContext<'_, '_>,
	) -> Result<ProcedureResidual> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let props = time_slice
			.0
			.unbox()
			.instrument_approach_procedure_property_group;

		fn designator_part<T: Inner<Inner = U>, U: ToString>(
			part: T,
		) -> Option<String> {
			part.inner_ref().map(ToString::to_string)
		}

		Ok(ProcedureResidual {
			props: props.procedure_property_group.unbox(),
			kind: ProcedureType::Approach,
			designator: [
				designator_part(props.approach_prefix),
				designator_part(props.approach_type).map(|kind| kind.replace('_', "/")),
				designator_part(props.multiple_identification),
				designator_part(props.copter_track).map(|track| format!("{track}°")),
				designator_part(props.circling_identification),
			]
			.into_iter()
			.filter_map(std::convert::identity)
			.collect::<Vec<_>>()
			.join(" "),
			runways: props.landing.into_inner(),
		})
	}
}

impl Feature for StandardInstrumentDeparture {
	type Residual = ProcedureResidual;

	async fn insert(
		mut self,
		_: &mut InsertionContext<'_, '_>,
	) -> Result<ProcedureResidual> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let props = time_slice
			.0
			.unbox()
			.standard_instrument_departure_property_group;

		Ok(ProcedureResidual {
			props: props.procedure_property_group.unbox(),
			kind: ProcedureType::Departure,
			designator: props
				.designator
				.into_inner()
				.ok_or(anyhow!("missing designator"))?,
			runways: props.takeoff.into_inner(),
		})
	}
}

impl Feature for StandardInstrumentArrival {
	type Residual = ProcedureResidual;

	async fn insert(
		mut self,
		_: &mut InsertionContext<'_, '_>,
	) -> Result<ProcedureResidual> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		let props = time_slice
			.0
			.unbox()
			.standard_instrument_arrival_property_group;

		Ok(ProcedureResidual {
			props: props.procedure_property_group.unbox(),
			kind: ProcedureType::Arrival,
			designator: props
				.designator
				.into_inner()
				.ok_or(anyhow!("missing designator"))?,
			runways: props.arrival.into_inner(),
		})
	}
}

impl Parse for CodeProcedurePhaseType {
	type Output = TransitionType;

	fn parse(self) -> TransitionType {
		match self {
			Self::Approach => TransitionType::Approach,
			Self::Common => TransitionType::Common,
			Self::EngineOut => TransitionType::EngineOut,
			Self::EnRoute => TransitionType::EnRoute,
			Self::Final => TransitionType::Final,
			Self::Missed | Self::MissedP | Self::MissedS => TransitionType::Missed,
			Self::Rwy => TransitionType::Runway,
			Self::String(_) => TransitionType::Other,
		}
	}
}
