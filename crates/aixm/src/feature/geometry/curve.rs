use anyhow::{Result, anyhow, bail};
use postgis_diesel::types::{LineString, Point};
use redpoint_aixm_schema::aixm::v5_1::Curve;
use redpoint_aixm_schema::gml::v3_2::{
	self as gml, AbstractCurveSegment, ArcByCenterPoint, CurveType,
	GeodesicString,
};

use super::Parse;
use super::generate_arc::generate_arc;
use crate::{Feature, InsertionContext, Unbox};

impl Feature for Curve {
	type Residual = LineString<Point>;

	async fn insert(
		self,
		ctx: &mut InsertionContext<'_, '_>,
	) -> Result<LineString<Point>> {
		let curve = match self {
			Self::Curve(curve) => curve,
			Self::ElevatedCurve(curve) => curve.curve_type.unbox(),
		};

		curve.curve_type.unbox().insert(ctx).await
	}
}

impl Feature for CurveType {
	type Residual = LineString<Point>;

	async fn insert(
		self,
		ctx: &mut InsertionContext<'_, '_>,
	) -> Result<LineString<Point>> {
		let mut string = LineString::new(None);

		for segment in self.segments.unbox().0 {
			match segment {
				AbstractCurveSegment::LineStringSegment(segment) => {
					use gml::line_string_segment_type::{Type2, Type3};

					let Type2::Group(points) = segment.content.value2.unbox() else {
						bail!("poslist/coordinates is deprecated")
					};

					let points = points
						.into_iter()
						.map(|point| -> Result<_> {
							match point {
								Type3::PointProperty(point) => point.parse(),
								Type3::Pos(point) => point.parse(),
								_ => bail!("unimplemented point type"),
							}
						})
						.collect::<Result<Vec<_>>>()?;

					string.add_points(points)?;
				},
				AbstractCurveSegment::GeodesicString(
					GeodesicString::GeodesicString(segment),
				) => {
					use gml::geodesic_string_type::Type2;

					let Type2::GeometricPositionGroup(points) =
						segment.content.value2.unbox()
					else {
						bail!("poslist is deprecated")
					};

					let points = points
						.into_iter()
						.map(|point| -> Result<_> {
							use gml::_geometric_position_group::Type;

							match point {
								Type::PointProperty(point) => point.parse(),
								Type::Pos(point) => point.parse(),
							}
						})
						.collect::<Result<Vec<_>>>()?;

					string.add_points(points)?;
				},
				AbstractCurveSegment::ArcByCenterPoint(segment) => {
					let (centre, radius, start, end) = match segment {
						ArcByCenterPoint::ArcByCenterPoint(arc) => {
							use gml::arc_by_center_point_type::Type2;

							(
								match arc.content.value2.unbox() {
									Type2::Pos(point) => point.parse()?,
									Type2::PointProperty(point) => point.parse()?,
									_ => bail!("unsupported point type"),
								},
								arc.content.radius.parse()?,
								arc
									.content
									.start_angle
									.unbox()
									.ok_or(anyhow!("missing start angle"))?
									.parse()?,
								arc
									.content
									.end_angle
									.unbox()
									.ok_or(anyhow!("missing end angle"))?
									.parse()?,
							)
						},
						ArcByCenterPoint::CircleByCenterPoint(circle) => {
							use gml::circle_by_center_point_type::Type2;

							(
								match circle.value2.unbox() {
									Type2::Pos(point) => point.parse()?,
									Type2::PointProperty(point) => point.parse()?,
									_ => bail!("unsupported point type"),
								},
								circle.radius.parse()?,
								0.0,
								360.0,
							)
						},
					};

					let mut arc =
						generate_arc(centre, radius, start, end, ctx.conn()).await?;

					arc.points.iter_mut().for_each(|point| point.srid = None);

					string.add_points(arc.points)?;
				},
				_ => bail!("unimplemented curve segment type"),
			}
		}

		Ok(string)
	}
}
