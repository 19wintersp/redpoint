use anyhow::{Result, bail};
use postgis_diesel::functions::st_buffer;
use postgis_diesel::sql_types::Geometry;
use postgis_diesel::types::{Point, Polygon};
use redpoint_aixm_schema::aixm::v5_1::{GeoBorderType as GeoBorder, Surface};
use redpoint_aixm_schema::gml::v3_2::{
	_Patches, AbstractCurve, AbstractRing, AbstractSurfacePatch, Curve,
};

use crate::{Feature, Id, InsertionContext, Unbox};

const EPSILON: f64 = 0.000_002; // ~.2 m latitude

impl Feature for Surface {
	type Residual = Polygon<Point>;

	async fn insert(
		self,
		ctx: &mut InsertionContext<'_, '_>,
	) -> Result<Polygon<Point>> {
		let surface = match self {
			Self::Surface(surface) => surface,
			Self::ElevatedSurface(surface) => surface.surface_type.unbox(),
		};

		let _Patches::Patches(mut patches) = surface.surface_type.patches.unbox()
		else {
			bail!("polygon/triangle patches are deprecated")
		};

		let patch = if patches.0.len() == 1 {
			patches.0.pop().unwrap()
		} else {
			bail!("multi-polygon surfaces are not supported")
		};

		let AbstractSurfacePatch::PolygonPatch(patch) = patch else {
			bail!("unsupported patch type")
		};

		if !patch.content.interior.is_empty() {
			bail!("interior rings are not supported")
		}

		let Some(ring) = patch.content.exterior.unbox() else {
			bail!("missing exterior ring")
		};

		let AbstractRing::Ring(ring) = ring.0.unbox() else {
			bail!("direct linear rings are not supported")
		};

		struct Member {
			points: Vec<Point>,
			first: Option<usize>,
			last: Option<usize>,
		}

		let mut members = Vec::new();
		let mut check_validity = false;

		for member in ring.content.curve_member {
			if let Some(id) = member.association_attribute_group.id() {
				check_validity = true;
				members.push(Member {
					points: ctx.insert::<GeoBorder>(id).await?.points.clone(),
					first: None,
					last: None,
				});
			} else if let Some(AbstractCurve::Curve(curve)) = member.content.0.unbox()
			{
				let curve = match curve {
					Curve::Curve(curve) => curve.insert(ctx).await?,
					Curve::Curve2(curve) => curve.insert(ctx).await?,
				};
				let last = curve.points.len() - 1;

				members.push(Member {
					points: curve.points,
					first: Some(0),
					last: Some(last),
				});
			} else {
				bail!("unsupported curve member")
			}
		}

		if members.len() > 1 {
			for i in 0..members.len() {
				let j = (i + 1) % members.len();
				let [prev, next] = members.get_disjoint_mut([i, j]).unwrap();

				let (search, target, index) = match (prev.last, next.first) {
					(None, Some(i)) => (&prev.points, &next.points[i], &mut prev.last),
					(Some(i), None) => (&next.points, &prev.points[i], &mut next.first),
					(None, None) => bail!("consecutive GeoBorder in ring"),
					(Some(_), Some(_)) => continue,
				};

				*index = search
					.iter()
					.map(|point| naive_distance(point, target))
					.enumerate()
					.min_by(|(_, d1), (_, d2)| d1.total_cmp(d2))
					.map(|(i, _)| i);
			}
		}

		let mut exterior: Vec<Point> = Vec::new();

		for member in members {
			let Some((first, last)) = member.first.zip(member.last) else {
				bail!("failed to join curve members")
			};

			if first <= last {
				exterior.extend_from_slice(&member.points[first..=last]);
			} else {
				exterior.extend(member.points[last..=first].iter().rev());
			}
		}

		exterior.dedup_by(|a, b| naive_distance(&a, &b) < EPSILON);

		if exterior.first() != exterior.last() {
			exterior.push(exterior[0]);
		}

		let polygon = Polygon {
			rings: vec![exterior],
			srid: None,
		};

		Ok(if check_validity {
			use diesel_async::RunQueryDsl;
			diesel::select(st_buffer::<Geometry, _, _, _>(polygon, 0.0, ""))
				.get_result(&mut ctx.conn())
				.await?
		} else {
			polygon
		})
	}
}

fn naive_distance(a: &Point, b: &Point) -> f64 {
	(a.x - b.x).hypot(a.y - b.y)
}
