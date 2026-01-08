use anyhow::{Result, anyhow};
use redpoint_aixm_schema::aixm::v5_1::{
	UomDistanceType, UomDistanceVerticalType, ValDistanceType,
	ValDistanceVerticalType,
};
use redpoint_data::model::{Distance, DistanceUnit};

use super::Parse;

impl Parse for ValDistanceType {
	type Output = Result<Distance>;

	fn parse(self) -> Result<Distance> {
		let (unit, conv) =
			self.uom.0.parse().flatten().ok_or(anyhow!("missing uom"))?;

		Ok(Distance {
			value: self.content as f32 * conv,
			unit,
		})
	}
}

impl Parse for ValDistanceVerticalType {
	type Output = Result<Distance>;

	fn parse(self) -> Result<Distance> {
		let (unit, conv) =
			self.uom.0.parse().flatten().ok_or(anyhow!("missing uom"))?;

		Ok(Distance {
			value: self.content.parse::<f32>()? * conv,
			unit,
		})
	}
}

impl Parse for UomDistanceType {
	type Output = Option<(DistanceUnit, f32)>;

	fn parse(self) -> Option<(DistanceUnit, f32)> {
		Some(match self {
			Self::Cm => (DistanceUnit::M, 0.01),
			Self::Ft => (DistanceUnit::Ft, 1.0),
			Self::Km => (DistanceUnit::M, 1000.0),
			Self::M => (DistanceUnit::M, 1.0),
			Self::Mi => (DistanceUnit::Sm, 1.0),
			Self::Nm => (DistanceUnit::Nm, 1.0),
			_ => return None,
		})
	}
}

impl Parse for UomDistanceVerticalType {
	type Output = Option<(DistanceUnit, f32)>;

	fn parse(self) -> Option<(DistanceUnit, f32)> {
		Some(match self {
			Self::Fl => (DistanceUnit::Ft, 100.0),
			Self::Ft => (DistanceUnit::Ft, 1.0),
			Self::M => (DistanceUnit::M, 1.0),
			Self::Sm => (DistanceUnit::M, 10.0),
			_ => return None,
		})
	}
}
