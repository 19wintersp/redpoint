use anyhow::Result;
use diesel::pg::CopyFormat;
use diesel::{ExecuteCopyFromDsl, PgConnection, QueryResult, RunQueryDsl};
use redpoint_data::schema::fir;

static FIR_DATA: &str = include_str!("../../../database/data/fir.csv");

#[tracing::instrument(skip_all)]
pub fn seed_database(conn: &mut PgConnection) -> Result<()> {
	conn.build_transaction().run(|conn| {
		diesel::delete(fir::table).execute(conn)?;

		diesel::copy_from(fir::table)
			.from_raw_data(fir::table, |w| -> QueryResult<()> {
				if let Err(err) = write!(w, "{}", FIR_DATA) {
					tracing::error!("{err}");
				}

				Ok(())
			})
			.with_format(CopyFormat::Csv)
			.execute(conn)?;

		Ok(())
	})
}
