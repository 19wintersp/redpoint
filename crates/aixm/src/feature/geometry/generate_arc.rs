use anyhow::Result;
use diesel::pg::Pg;
use diesel::prelude::*;
use diesel::serialize::ToSql;
use diesel::sql_types::Float;
use diesel_async::RunQueryDsl;
use postgis_diesel::sql_types::Geometry;
use postgis_diesel::types::{LineString, Point};
use redpoint_data::Connection;

#[derive(QueryableByName)]
struct GenerateArc {
	#[diesel(sql_type = Geometry)]
	arc: LineString<Point>,
}

pub async fn generate_arc(
	centre: Point,
	radius: impl ToSql<Float, Pg> + Send,
	start: f32,
	end: f32,
	mut conn: &Connection,
) -> Result<LineString<Point>> {
	Ok(
		diesel::sql_query(include_str!("generate_arc.sql"))
			.bind::<Geometry, _>(centre)
			.bind::<Float, _>(radius)
			.bind::<Float, _>(start)
			.bind::<Float, _>(end)
			.get_result::<GenerateArc>(&mut conn)
			.await?
			.arc,
	)
}
