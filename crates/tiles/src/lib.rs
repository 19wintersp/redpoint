use actix_web::{
	HttpMessage, HttpRequest, HttpResponse, Result as ActixResult,
};
use martin::MartinResult;
use martin::config::file::postgres::PostgresConfig;
use martin::config::file::{Config, ServerState};
use martin::srv::DynTileSource;
use martin_core::config::OptOneMany;
use martin_tile_utils::TileCoord;

const DEFAULT_SRID: i32 = 4326;
static SOURCES: &str = concat!(
	"aerodrome,airspace,fir,instrumentpoint,navaidsystem,obstacle,",
	"routesegmentview,runway,sigmet,visualpoint",
);

#[derive(Debug, Clone)]
pub struct TileServerConfig {
	pub database_url: String,
	pub cache_size: Option<u64>,
}

pub struct TileServer {
	state: ServerState,
}

impl TileServer {
	pub async fn new(config: TileServerConfig) -> MartinResult<Self> {
		let mut config = Config {
			cache_size_mb: config.cache_size,
			postgres: OptOneMany::One(PostgresConfig {
				connection_string: Some(config.database_url),
				default_srid: Some(DEFAULT_SRID),
				..Default::default()
			}),
			..Default::default()
		};

		config.finalize()?;

		Ok(Self {
			state: config.resolve().await?,
		})
	}

	pub async fn get(
		&self,
		z: u8,
		x: u32,
		y: u32,
		req: HttpRequest,
	) -> ActixResult<HttpResponse> {
		let src = DynTileSource::new(
			&self.state.tiles,
			SOURCES,
			Some(z),
			"",
			req.get_header(),
			req.get_header(),
			None,
			self.state.tile_cache.as_ref(),
		)?;

		src.get_http_response(TileCoord { z, x, y }).await
	}

	pub fn invalidate_cache(&self) {
		if let Some(cache) = &self.state.tile_cache {
			cache.invalidate_all();
		}
	}
}
