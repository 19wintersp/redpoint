mod inner;
mod parse;
mod reader;

pub use inner::*;
pub use parse::*;
pub use reader::*;

pub type Namespace<'a> = quick_xml::name::Namespace<'a>;

#[doc(hidden)]
pub const fn namespace(s: &'static [u8]) -> Namespace<'static> {
	quick_xml::name::Namespace(s)
}

pub trait SimpleType: SimpleParse {}

impl SimpleType for bool {}
impl SimpleType for usize {}
impl SimpleType for isize {}
impl SimpleType for f64 {}
impl SimpleType for String {}

#[derive(Debug)]
pub struct List<T: SimpleType>(pub Vec<T>);

impl<T: SimpleType> SimpleParse for List<T> {
	fn parse(content: &str) -> ParseResult<Self> {
		Ok(Self(
			content
				.split_ascii_whitespace()
				.map(|item| T::parse(item))
				.collect::<Result<_, _>>()?,
		))
	}
}

impl<T: SimpleType> SimpleType for List<T> {}

impl<T: SimpleType> Inner for List<T> {
	type Inner = Self;

	fn into_inner(self) -> Option<Self> {
		Some(self)
	}

	fn inner_ref(&self) -> Option<&Self> {
		Some(&self)
	}
}

#[derive(Debug)]
pub enum Never {}

impl Parse for Never {
	type Output = Self;

	fn parse<'a>(_: &mut Reader<'a>) -> ParseResult<Self> {
		Err(ParseError::Unparseable)
	}
}

impl_simple_inner!(in Never);

#[derive(Debug)]
pub struct AnyElement;

impl Parse for AnyElement {
	type Output = Self;

	fn match_next_element<'a>(_reader: &mut Reader<'a>) -> ParseResult<bool> {
		Ok(true)
	}

	fn parse<'a>(reader: &mut Reader<'a>) -> ParseResult<Self::Output> {
		reader.enter_element()?;
		reader.exit_element(None, None::<&'static [u8]>)?;
		Ok(Self)
	}
}

impl_simple_inner!(in AnyElement);
