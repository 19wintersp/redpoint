use std::any::Any;
use std::collections::HashMap;

use anyhow::{Result, anyhow, bail};
use redpoint_aixm_schema::aixm::v5_1::AbstractAixmFeature;
use redpoint_aixm_schema::aixm::v5_1::message::BasicMessageMemberAixmPropertyType;
use redpoint_data::Connection;
use uuid::Uuid;

use crate::{AbstractFeature, Dependency, Feature, Id, Unbox};

pub struct Context<'a> {
	features: Vec<MetaFeature>,
	ids: HashMap<Uuid, usize>,
	source: Option<Uuid>,
	conn: &'a Connection,
}

struct MetaFeature {
	feature: Option<AbstractAixmFeature>,
	dependencies: Vec<usize>,
	residual: Option<Box<dyn Any + Send>>,
}

impl<'a> Context<'a> {
	pub fn new(
		members: Vec<BasicMessageMemberAixmPropertyType>,
		source: Option<Uuid>,
		conn: &'a Connection,
	) -> Self {
		let mut features = members
			.into_iter()
			.map(|member| MetaFeature {
				feature: Some(member.content.value2.unbox().0.unbox()),
				dependencies: Vec::new(),
				residual: None,
			})
			.collect::<Vec<_>>();
		let ids = features
			.iter()
			.enumerate()
			.filter_map(|(i, feature)| {
				feature.feature.as_ref().unwrap().id().map(|id| (id, i))
			})
			.collect::<HashMap<_, _>>();

		for dependency in 0..features.len() {
			let dependents = features[dependency]
				.feature
				.as_ref()
				.unwrap()
				.dependents()
				.into_iter()
				.filter_map(|id| {
					ids.get(&id).copied().or_else(|| {
						tracing::debug!("dependent {id} not found");
						None
					})
				})
				.collect::<Vec<_>>();

			for dependent in &dependents {
				features[*dependent].dependencies.push(dependency);
			}
		}

		Self {
			features,
			ids,
			source,
			conn,
		}
	}

	pub async fn insert_all(mut self) -> Result<()> {
		for i in 0..self.features.len() {
			let _ = self.insert_index(i).await;
		}

		Ok(())
	}

	async fn insert_index(&mut self, i: usize) -> Result<()> {
		let meta = &mut self.features[i];
		if let Some(feature) = meta.feature.take() {
			for dependency in self.features[i].dependencies.clone() {
				Box::pin(self.insert_index(dependency)).await?;
			}

			let result = feature
				.insert(&mut InsertionContext {
					index: i,
					context: self,
				})
				.await;

			match result {
				Ok(residual) => {
					self.features[i].residual = Some(residual);
					Ok(())
				},
				Err(error) => {
					tracing::error!("processing {i}: {error}");
					Err(error)
				},
			}
		} else if meta.residual.is_none() {
			bail!("requested insertion {i} failed earlier")
		} else {
			Ok(())
		}
	}

	async fn insert(&mut self, id: Uuid) -> Result<Option<usize>> {
		if let Some(i) = self.ids.get(&id).copied() {
			Box::pin(self.insert_index(i)).await?;
			Ok(Some(i))
		} else {
			Ok(None)
		}
	}

	fn dependencies(
		&self,
		index: usize,
	) -> impl Iterator<Item = &Box<dyn Any + Send>> {
		if self.features[index].dependencies.is_empty() {
			tracing::debug!("dependencies called for {index} with no deps");
		}

		self.features[index]
			.dependencies
			.iter()
			.filter_map(|dependency| self.features[*dependency].residual.as_ref())
	}
}

pub struct InsertionContext<'a, 'b> {
	index: usize,
	context: &'a mut Context<'b>,
}

impl InsertionContext<'_, '_> {
	pub async fn try_insert(&mut self, dependency: Uuid) -> Result<()> {
		self.context.insert(dependency).await?;
		Ok(())
	}

	pub async fn insert<T: Feature>(
		&mut self,
		dependency: Uuid,
	) -> Result<&T::Residual> {
		let i = self
			.context
			.insert(dependency)
			.await?
			.ok_or(anyhow!("missing dependency {dependency}"))?;
		self.context.features[i]
			.residual
			.as_ref()
			.map(|boxed| boxed.as_ref())
			.ok_or(anyhow!("insertion resolved without residual"))?
			.downcast_ref()
			.ok_or(anyhow!("downcast failed"))
	}

	pub fn dependencies<T: Feature>(&self) -> impl Iterator<Item = &T::Residual> {
		self
			.context
			.dependencies(self.index)
			.filter_map(|residual| {
				let downcast = residual.downcast_ref();
				if downcast.is_none() {
					tracing::debug!(
						"downcast failed from ({:?}) to {} ({:?}) residual {}",
						residual.type_id(),
						std::any::type_name::<T::Residual>(),
						std::any::TypeId::of::<T::Residual>(),
						std::any::type_name::<T>(),
					);
				}
				downcast
			})
	}

	pub fn source(&self) -> Option<Uuid> {
		self.context.source
	}

	pub fn conn(&self) -> &Connection {
		&self.context.conn
	}
}
