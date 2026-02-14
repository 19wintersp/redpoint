use std::fmt::{Debug, Display, Formatter};

use actix_web::ResponseError;

pub type Result<T, E = Error> = std::result::Result<T, E>;

pub trait ResultHelper<T> {
	fn log_err(self) -> Result<T>;
}

impl<T, E: Debug + Display> ResultHelper<T> for Result<T, E> {
	fn log_err(self) -> Result<T> {
		self.map_err(|err| {
			tracing::error!("{err}");
			Error
		})
	}
}

#[derive(Debug)]
pub struct Error;

impl Display for Error {
	fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
		write!(f, "internal server error")
	}
}

impl ResponseError for Error {}
