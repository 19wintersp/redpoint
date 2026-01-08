pub mod model;
pub mod schema;

use diesel::QueryResult;
pub use diesel_async::AsyncPgConnection as Connection;
use model::Source;
use uuid::Uuid;

pub trait Importer: Send {
	type Error;

	fn description(&self) -> &str;
	fn import(
		self,
		conn: &mut Connection,
		source: Uuid,
	) -> impl Future<Output = Result<(), Self::Error>> + Send;
}

#[tracing::instrument(skip(importer, conn))]
pub async fn import<I: Importer>(
	importer: I,
	meta: Option<&str>,
	conn: &mut Connection,
) -> QueryResult<Result<Uuid, I::Error>> {
	conn
		.build_transaction()
		.run(|conn| {
			Box::pin(async move {
				let description = importer.description();
				let source = match meta {
					Some(meta) => {
						let description = format!("{description} ({meta})");
						Source::insert_new(&description, conn).await
					},
					None => Source::insert_new(description, conn).await,
				}?;

				Ok(importer.import(conn, source.id).await.map(|_| source.id))
			})
		})
		.await
}
