use std::any::Any;

use anyhow::Result;
use redpoint_aixm_schema::aixm::v5_1::AbstractAixmFeature;
use uuid::Uuid;

use crate::{AbstractFeature, Dependency, Id, InsertionContext};

macro_rules! dispatch {
	(
		for $variants:tt
		impl $trait:ident for $ident:ident $impl:tt
		$( impl $ntrait:ident for $nident:ident $nimpl:tt )+
	) => {
		dispatch! {
			for $variants
			impl $trait for $ident $impl
		}

		dispatch! {
			for $variants
			$( impl $ntrait for $nident $nimpl )+
		}
	};

	( for $variants:tt ) => {};

	(
		for $variants:tt
		impl $trait:ident for $ident:ident {
			fn $method:ident $params:tt -> $return:ty {
				match $match:ident $block:tt
			}
		}
	) => {
		impl $trait for $ident {
			fn $method $params -> $return {
				dispatch! {
					for $variants
					match $match $block
				}
			}
		}
	};

	(
		for $variants:tt
		impl $trait:ident for $ident:ident {
			async fn $method:ident $params:tt -> $return:ty {
				match $match:ident $block:tt
			}
		}
	) => {
		impl $trait for $ident {
			async fn $method $params -> $return {
				dispatch! {
					for $variants
					match $match $block
				}
			}
		}
	};

	(
		for [ $( $variant:ident, )* ]
		match $match:ident {
			$inner:ident => $expr:expr ,
			$( _ => $default:expr $( , )? )?
		}
	) => {
		match $match {
			$( Self::$variant($inner) => $expr, )*
			$( _ => $default, )?
		}
	};
}

dispatch! {
	for [
		AbstractNavaidEquipment,
		AbstractProcedure,
		AeronauticalGroundLight,
		AirportHeliport,
		Airspace,
		DesignatedPoint,
		GeoBorder,
		HoldingPattern,
		Navaid,
		Route,
		RouteSegment,
		Runway,
		RunwayCentrelinePoint,
		RunwayDirection,
		VerticalStructure,
	]

	impl Id for AbstractAixmFeature {
		fn id(&self) -> Option<Uuid> {
			match self {
				inner => Id::id(inner),
				_ => None,
			}
		}
	}

	impl Dependency for AbstractAixmFeature {
		fn dependents(&self) -> Vec<Uuid> {
			match self {
				inner => Dependency::dependents(inner),
				_ => Vec::new(),
			}
		}
	}

	impl AbstractFeature for AbstractAixmFeature {
		async fn insert(
			self,
			ctx: &mut InsertionContext<'_, '_>,
		) -> Result<Box<dyn Any + Send>> {
			match self {
				inner => AbstractFeature::insert(inner, ctx).await,
				_ => {
					let boxed: Box<dyn Any + Send> = Box::new(());
					Ok(boxed)
				},
			}
		}
	}
}
