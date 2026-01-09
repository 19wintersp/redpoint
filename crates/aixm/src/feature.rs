macro_rules! altitude {
	($props:expr, $limit:ident, $datum:ident) => {
		$props.$limit.unbox().zip($props.$datum.unbox()).and_then(
			|(limit, datum)| limit.zip(datum).parse().transpose().ok().flatten(),
		)
	};
}

mod aerodrome;
mod airspace;
mod altitude;
mod distance;
mod feature;
mod geometry;
mod hold;
mod military;
mod navaid;
mod obstacle;
mod point;
mod procedure;
mod route;
mod speed;

use std::any::Any;

use anyhow::Result;
use redpoint_aixm_schema::aixm::v5_1::{
	AbstractAixmFeatureBaseType, AbstractAixmFeatureType, CodeYesNoType,
};
use redpoint_aixm_schema::gml::v3_2::AssociationAttributeGroup;
use redpoint_xsd::{Extends, Inner};
use uuid::Uuid;

use crate::{InsertionContext, Unbox};

trait AutoId {}

pub trait Id {
	fn id(&self) -> Option<Uuid>;
}

impl<T: AutoId + Inner<Inner = U>, U: Extends<AbstractAixmFeatureType>> Id
	for T
{
	fn id(&self) -> Option<Uuid> {
		self
			.inner_ref()?
			.base_ref()
			.abstract_aixm_feature_base_type
			.id()
	}
}

impl Id for AbstractAixmFeatureBaseType {
	fn id(&self) -> Option<Uuid> {
		self
			.content
			.identifier
			.as_ref()
			.as_ref()
			.and_then(|identifier| identifier.content.content.parse().ok())
	}
}

impl Id for AssociationAttributeGroup {
	fn id(&self) -> Option<Uuid> {
		self.simple_link.href.0.as_ref()?.parse().ok()
	}
}

pub trait Dependency {
	fn dependents(&self) -> Vec<Uuid> {
		Vec::new()
	}
}

pub trait AbstractFeature {
	async fn insert(
		self,
		ctx: &mut InsertionContext<'_, '_>,
	) -> Result<Box<dyn Any + Send>>;
}

pub trait Feature: Sized {
	type Residual: Any + Send;

	async fn insert(
		self,
		ctx: &mut InsertionContext<'_, '_>,
	) -> Result<Self::Residual>;
}

impl<T: Dependency + Feature> AbstractFeature for T {
	async fn insert(
		self,
		ctx: &mut InsertionContext<'_, '_>,
	) -> Result<Box<dyn Any + Send>> {
		<Self as Feature>::insert(self, ctx).await.map(|residual| {
			let boxed: Box<dyn Any + Send> = Box::new(residual);
			boxed
		})
	}
}

trait Parse {
	type Output;

	fn parse(self) -> Self::Output;
}

impl<T: Parse> Parse for Box<T> {
	type Output = T::Output;

	fn parse(self) -> T::Output {
		self.unbox().parse()
	}
}

impl<T: Parse> Parse for Option<T> {
	type Output = Option<T::Output>;

	fn parse(self) -> Self::Output {
		self.map(Parse::parse)
	}
}

impl Parse for CodeYesNoType {
	type Output = Option<bool>;

	fn parse(self) -> Option<bool> {
		match self {
			Self::Yes => Some(true),
			Self::No => Some(false),
			_ => None,
		}
	}
}
