use redpoint_aixm_schema::aixm::v5_1::{
	CodeMilitaryOperationsType, CodeMilitaryStatusType,
};
use redpoint_data::model::MilitaryStatus;

use super::Parse;

impl Parse for CodeMilitaryOperationsType {
	type Output = Option<MilitaryStatus>;

	fn parse(self) -> Option<MilitaryStatus> {
		match self {
			Self::Civil => None,
			Self::Joint => Some(MilitaryStatus::Joint),
			Self::Mil => Some(MilitaryStatus::Military),
			_ => Some(MilitaryStatus::Other),
		}
	}
}

impl Parse for CodeMilitaryStatusType {
	type Output = Option<MilitaryStatus>;

	fn parse(self) -> Option<MilitaryStatus> {
		match self {
			Self::Civil => None,
			Self::All => Some(MilitaryStatus::Joint),
			Self::Mil => Some(MilitaryStatus::Military),
			_ => Some(MilitaryStatus::Other),
		}
	}
}
