use std::borrow::Cow;
use std::str::FromStr;

use quick_xml::Error as XmlError;
use thiserror::Error;

use crate::{Reader, SimpleType};

pub trait Parse {
	type Output;

	fn match_next_element<'a>(_reader: &mut Reader<'a>) -> ParseResult<bool> {
		Ok(true)
	}

	fn parse<'a>(reader: &mut Reader<'a>) -> ParseResult<Self::Output>;
}

impl<T: SimpleType> Parse for T {
	type Output = Self;

	fn parse<'a>(reader: &mut Reader<'a>) -> ParseResult<Self> {
		reader.read_content().and_then(|s| SimpleParse::parse(&s))
	}
}

pub fn parse<T: Parse>(source: &str) -> ParseResult<T::Output> {
	let mut reader = Reader::new(source);
	T::parse(&mut reader)
}

pub trait SimpleParse: Sized {
	fn parse(content: &str) -> ParseResult<Self>;
}

impl<T: FromStr> SimpleParse for T
where
	T::Err: ToString,
{
	fn parse(content: &str) -> ParseResult<Self> {
		content
			.parse()
			.map_err(|err: T::Err| ParseError::FromStr(err.to_string()))
	}
}

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ParseError {
	#[error("xml parsing error at +{offset}: {error}")]
	Xml { error: XmlError, offset: u64 },
	#[error("expected content, found eof")]
	UnexpectedEof,
	#[error("simple type parse error: {0}")]
	FromStr(String),
	#[error("parse called for unreachable element")]
	Unparseable,
	#[error("{0}")]
	Custom(Cow<'static, str>),
}

impl From<&'static str> for ParseError {
	fn from(from: &'static str) -> Self {
		ParseError::Custom(Cow::Borrowed(from))
	}
}

impl From<String> for ParseError {
	fn from(from: String) -> Self {
		ParseError::Custom(Cow::Owned(from))
	}
}

pub type ParseResult<T> = Result<T, ParseError>;
