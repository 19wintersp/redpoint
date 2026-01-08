mod curve;
mod generate_arc;
mod surface;

use anyhow::{Result, anyhow, bail};
use postgis_diesel::types::{LineString, Point};
use redpoint_aixm_schema::aixm::v5_1::{
	self as aixm, ElevatedPointPropertyType, ElevatedPointType,
	GeoBorderType as GeoBorder, PointPropertyType, PointType,
};
use redpoint_aixm_schema::gml::v3_2::{
	self as gml, DirectPositionType, MeasureType, UomIdentifier,
};

use super::{AutoId, Parse};
use crate::{Dependency, Feature, InsertionContext, Unbox};

impl AutoId for GeoBorder {}

impl Dependency for GeoBorder {}

impl Feature for GeoBorder {
	type Residual = LineString<Point>;

	async fn insert(
		mut self,
		ctx: &mut InsertionContext<'_, '_>,
	) -> Result<LineString<Point>> {
		let Some(time_slice) = self.time_slice.pop() else {
			bail!("missing time slice")
		};

		time_slice
			.0
			.unbox()
			.geo_border_property_group
			.border
			.unbox()
			.flatten()
			.ok_or(anyhow!("missing content"))?
			.curve
			.unbox()
			.insert(ctx)
			.await
	}
}

impl Parse for gml::PointPropertyType {
	type Output = Result<Point>;

	fn parse(self) -> Result<Point> {
		self
			.content
			.0
			.parse()
			.ok_or(anyhow!("missing point"))
			.flatten()
	}
}

impl Parse for gml::Point {
	type Output = Result<Point>;

	fn parse(self) -> Result<Point> {
		match self {
			Self::Point(point) => point.parse(),
			Self::Point2(point) => point.parse(),
		}
	}
}

impl Parse for PointPropertyType {
	type Output = Result<Point>;

	fn parse(self) -> Result<Point> {
		self.point.parse()
	}
}

impl Parse for aixm::Point {
	type Output = Result<Point>;

	fn parse(self) -> Result<Point> {
		match self {
			Self::Point(point) => point.parse(),
			Self::ElevatedPoint(point) => point.parse(),
		}
	}
}

impl Parse for ElevatedPointPropertyType {
	type Output = Result<Point>;

	fn parse(self) -> Result<Point> {
		self.elevated_point.parse()
	}
}

impl Parse for ElevatedPointType {
	type Output = Result<Point>;

	fn parse(self) -> Result<Point> {
		self.point_type.parse()
	}
}

impl Parse for PointType {
	type Output = Result<Point>;

	fn parse(self) -> Result<Point> {
		use redpoint_aixm_schema::gml::v3_2::point_type;

		let point_type::Type2::Pos(pos) = self.point_type.value2.unbox() else {
			bail!("coordinates are deprecated")
		};

		pos.parse()
	}
}

impl Parse for gml::PointType {
	type Output = Result<Point>;

	fn parse(self) -> Result<Point> {
		let gml::point_type::Type2::Pos(pos) = self.value2.unbox() else {
			bail!("coordinates are deprecated")
		};

		pos.parse()
	}
}

impl Parse for DirectPositionType {
	type Output = Result<Point>;

	fn parse(self) -> Result<Point> {
		let coords = self.content.0;

		if coords.len() == 2 {
			let (lat, lon) = match self
				.srs_reference_group
				.srs_name
				.0
				.as_ref()
				.map(|s| s.as_str())
			{
				Some("urn:ogc:def:crs:EPSG::3395") => {
					use std::f64::consts::FRAC_PI_2;

					const WGS84_A: f64 = 6378137.0;
					const WGS84_T2: f64 = 297.9248223277733686;
					const WGS84_T4: f64 = 152163.6288477343030;
					const WGS84_T6: f64 = 56671212.15515442459;
					const WGS84_T8: f64 = 18767083518.65209433;

					// these coordinates are flipped due to an error in the dataset
					let (n, e) = (coords[0], coords[1]);

					// conversion of World Mercator (EPSG 3395) coordinates to WGS 84
					// based on formulae provided by IOGP (EPSG) Geomatics note 7.2
					let t = (-n / WGS84_A).exp();
					let chi = FRAC_PI_2 - 2.0 * t.atan();
					let lon = e / WGS84_A;
					let lat = chi
						+ (2.0 * chi).sin() / WGS84_T2
						+ (4.0 * chi).sin() / WGS84_T4
						+ (6.0 * chi).sin() / WGS84_T6
						+ (8.0 * chi).sin() / WGS84_T8;

					(lon.to_degrees(), lat.to_degrees())
				},
				Some("urn:ogc:def:crs:EPSG::4326") | None => (coords[0], coords[1]),
				Some(other) => bail!("unsupported crs {other:?}"),
			};

			Ok(Point::new(lon, lat, None))
		} else {
			bail!("expected 2 coordinates, found {}", coords.len())
		}
	}
}

impl Parse for MeasureType {
	type Output = Result<f32>;

	fn parse(self) -> Result<f32> {
		let Some(UomIdentifier::UomSymbol(uom) | UomIdentifier::UomUri(uom)) =
			self.uom.0
		else {
			bail!("missing uom")
		};

		let conv = match uom.as_str() {
			"deg" => 1.0,
			"m" | "M" => 1.0,
			"[ft_i]" => 0.3048,
			"[nmi_i]" => 1852.0,
			_ => bail!("unknown uom"),
		};

		Ok(self.content as f32 * conv)
	}
}
