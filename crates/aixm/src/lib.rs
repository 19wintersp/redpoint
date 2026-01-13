mod context;
mod feature;

use std::borrow::Cow;

use anyhow::Error;
use context::{Context, InsertionContext};
use feature::{AbstractFeature, Dependency, Feature, Id};
use redpoint_data::{Connection, Importer};
use uuid::Uuid;

pub struct Message<'a> {
	source: &'a str,
	title: &'a str,
}

impl<'a> Message<'a> {
	pub fn new(source: &'a str) -> Self {
		let mut this = Self {
			source,
			title: "AIXM",
		};

		static TITLE_OPEN: &str = "<gmd:title>";
		static TITLE_CLOSE: &str = "</gmd:title>";

		// naive method to find content of gmd:title: gmd schema states gmd:title
		// contains 0.. gco:CharacterString elements; we read the first of each
		if let Some((i, j)) = source
			.find(TITLE_OPEN)
			// use and_then to avoid searching unnecessarily if opening tag missing
			.and_then(|i| Some(i).zip(source.find(TITLE_CLOSE)))
		{
			if i < j {
				let title = &source[i + TITLE_OPEN.len()..j];

				if let Some((i, j)) = title.find('>').zip(title.find("</")) {
					if i < j {
						this.title = &title[i + 1..j];
					}
				}
			}
		}

		this
	}
}

impl Importer for Message<'_> {
	type Error = Error;

	fn description(&self) -> Cow<'_, str> {
		Cow::Borrowed(self.title)
	}

	fn import(
		self,
		conn: &mut Connection,
		source_id: Uuid,
	) -> impl Future<Output = Result<(), Self::Error>> + Send {
		use std::time::Instant;

		use redpoint_aixm_schema::aixm::v5_1::message::AixmBasicMessage;

		async move {
			// unforunately a clone is necessary to prevent borrowed data escaping
			let source = self.source.to_owned();

			let message = tokio::task::spawn_blocking(move || {
				let start = Instant::now();
				let result = redpoint_aixm_schema::parse::<AixmBasicMessage>(&source);
				tracing::info!("parsed in {:?}", start.elapsed());
				result
			})
			.await??;

			let members = message.aixm_basic_message_property_group.unbox().0;
			Context::new(members, Some(source_id), &conn)
				.insert_all()
				.await?;

			Ok(())
		}
	}
}

trait Unbox {
	type Inner;

	fn unbox(self) -> Self::Inner;
}

impl<T> Unbox for Box<T> {
	type Inner = T;

	fn unbox(self) -> T {
		*self
	}
}
