use anyhow::{Result, anyhow};
use redpoint_aixm_schema::aixm::v5_1::{UomSpeedType, ValSpeedType};
use redpoint_data::model::{Speed, SpeedUnit};

use super::Parse;

impl Parse for ValSpeedType {
	type Output = Result<Speed>;

	fn parse(self) -> Result<Speed> {
		let (unit, conv) =
			self.uom.0.parse().flatten().ok_or(anyhow!("missing uom"))?;

		Ok(Speed {
			value: self.content as f32 * conv,
			unit,
		})
	}
}

impl Parse for UomSpeedType {
	type Output = Option<(SpeedUnit, f32)>;

	fn parse(self) -> Option<(SpeedUnit, f32)> {
		Some(match self {
			Self::KmH => (SpeedUnit::Knot, 0.539956803),
			Self::Kt => (SpeedUnit::Knot, 1.0),
			Self::Mach => (SpeedUnit::Mach, 1.0),
			Self::MSec => (SpeedUnit::Knot, 1.94384449),
			Self::Mph => (SpeedUnit::Knot, 0.868976242),
			_ => return None,
		})
	}
}
