use anyhow::{Result, bail};
use redpoint_aixm_schema::aixm::v5_1::{
	CodeVerticalReferenceType, ValDistanceVerticalType,
};
use redpoint_data::model::{Altitude, VerticalDatum};

use super::Parse;

impl Parse for (ValDistanceVerticalType, CodeVerticalReferenceType) {
	type Output = Result<Altitude>;

	fn parse(self) -> Result<Altitude> {
		Ok(Altitude {
			distance: self.0.parse()?,
			datum: self.1.parse()?,
		})
	}
}

impl Parse for CodeVerticalReferenceType {
	type Output = Result<VerticalDatum>;

	fn parse(self) -> Result<VerticalDatum> {
		Ok(match self {
			Self::Sfc => VerticalDatum::Sfc,
			Self::Msl => VerticalDatum::Msl,
			Self::W84 => VerticalDatum::W84,
			Self::Std => VerticalDatum::Std,
			Self::String(other) => bail!("unknown datum {other:?}"),
		})
	}
}
