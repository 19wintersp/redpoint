use std::borrow::Cow;

use quick_xml::events::{BytesStart, Event};
use quick_xml::name::{LocalName, Namespace, QName, ResolveResult};
use quick_xml::{Error as XmlError, NsReader};

use super::{ParseError, ParseResult};

static NS_XSI: Namespace =
	Namespace(b"http://www.w3.org/2001/XMLSchema-instance");
static NS_XLINK: Namespace = Namespace(b"http://www.w3.org/1999/xlink");

pub struct Reader<'src> {
	reader: NsReader<&'src [u8]>,
	peeked: Option<Event<'src>>,
	in_empty: bool,
	stack: Vec<TagContent<'src>>,
	position: u64,
}

impl<'src> Reader<'src> {
	pub fn new(source: &'src str) -> Self {
		Self {
			reader: NsReader::from_str(source),
			peeked: None,
			in_empty: false,
			stack: Vec::new(),
			position: 0,
		}
	}

	fn wrap_error(&self, error: XmlError) -> ParseError {
		ParseError::Xml {
			error,
			offset: self.position(),
		}
	}

	fn peek_event(&mut self) -> ParseResult<&Event<'src>> {
		if self.peeked.is_none() {
			let event = self
				.reader
				.read_event()
				.map_err(|err| self.wrap_error(err))?;
			self.peeked = Some(event);
		}

		Ok(self.peeked.as_ref().unwrap())
	}

	fn read_event(&mut self) -> ParseResult<Event<'src>> {
		self.peek_event()?;
		self.position = self.reader.buffer_position();
		Ok(self.peeked.take().unwrap())
	}

	fn resolve_namespace(&self, name: QName<'_>) -> Option<Namespace<'_>> {
		match self.reader.resolve_element(name).0 {
			ResolveResult::Bound(namespace) => Some(namespace),
			_ => None,
		}
	}

	pub fn position(&self) -> u64 {
		self.position
	}

	pub fn enter_element<'rdr>(
		&'rdr mut self,
	) -> ParseResult<Option<Tag<'src, 'rdr>>>
	where
		'src: 'rdr,
	{
		if self.in_empty {
			return Ok(None)
		}

		loop {
			match self.peek_event()? {
				Event::Start(_) | Event::Empty(_) => {
					let event = self.read_event()?;

					self.in_empty = matches!(event, Event::Empty(_));

					let (Event::Start(tag) | Event::Empty(tag)) = event else {
						unreachable!();
					};

					self.stack.push(TagContent {
						tag,
						empty: self.in_empty,
					});

					break Ok(Some(Tag {
						reader: self,
						tag: self.stack.last().unwrap(),
					}))
				},
				Event::End(_) => break Ok(None),
				Event::Eof => break Err(ParseError::UnexpectedEof),
				_ => {
					self.read_event()?;
				},
			}
		}
	}

	pub fn exit_element(
		&mut self,
		namespace: Option<Namespace>,
		local: Option<impl AsRef<[u8]>>,
	) -> ParseResult<()> {
		let out = self.stack.pop().unwrap();

		if !std::mem::take(&mut self.in_empty) {
			let mut count = 1;
			let mut did_count_above_one = false;
			loop {
				match self.read_event()? {
					Event::Start(tag) => {
						if count <= 1 {
							if let Some(local) = local.as_ref() {
								eprintln!(
									"[reader::exit_element] skip {} exiting {} ({}) @ :{} ({count})",
									std::str::from_utf8(tag.name().0).unwrap(),
									std::str::from_utf8(out.tag.name().0).unwrap(),
									std::str::from_utf8(local.as_ref()).unwrap(),
									self.position(),
								)
							};
						}
						if count == 1 {
							did_count_above_one = true;
						}
						count += 1;
					},
					Event::End(tag) => {
						count -= 1;
						if count <= 1 && did_count_above_one {
							if let Some(local) = local.as_ref() {
								eprintln!(
									"[reader::exit_element] skipped {} exiting {} ({}) @ :{} ({count})",
									std::str::from_utf8(tag.name().0).unwrap(),
									std::str::from_utf8(out.tag.name().0).unwrap(),
									std::str::from_utf8(local.as_ref()).unwrap(),
									self.position(),
								)
							}
						}
						if count <= 0 {
							if let Some(local) = local.as_ref() {
								if tag.local_name().as_ref() == local.as_ref() {
									let name_owned = QName(&tag.name().0.to_vec());
									if self.resolve_namespace(name_owned) == namespace {
										if did_count_above_one {
											eprintln!("[reader::exit_element] thus quit");
										}
										return Ok(())
									}
								}
							} else {
								return Ok(())
							}
						}
					},
					Event::Empty(tag) if count <= 1 => {
						did_count_above_one = true;
						if let Some(local) = local.as_ref() {
							eprintln!(
								"[reader::exit_element] skip/ped {} exiting {} ({}) @ :{} ({count})",
								std::str::from_utf8(tag.name().0).unwrap(),
								std::str::from_utf8(out.tag.name().0).unwrap(),
								std::str::from_utf8(local.as_ref()).unwrap(),
								self.position(),
							)
						}
					},
					Event::Eof => return Err(ParseError::UnexpectedEof),
					_ => (),
				}
			}
		}

		Ok(())
	}

	pub fn match_next_element(
		&mut self,
		namespace: Option<Namespace>,
		local: impl AsRef<[u8]>,
	) -> ParseResult<bool> {
		if self.in_empty {
			return Ok(false)
		}

		Ok(loop {
			match self.peek_event()? {
				Event::Start(tag) | Event::Empty(tag) => {
					break if tag.local_name().as_ref() == local.as_ref() {
						let name_owned = QName(&tag.name().0.to_vec());
						self.resolve_namespace(name_owned) == namespace
					} else {
						false
					}
				},
				Event::End(_) | Event::Eof => break false,
				_ => {
					self.read_event()?;
				},
			}
		})
	}

	pub fn read_content(&mut self) -> ParseResult<String> {
		let mut buffer = Vec::new();

		if !self.in_empty {
			let mut count = 1;
			loop {
				match self.peek_event()? {
					Event::Start(_) => count += 1,
					Event::End(_) if count == 1 => break,
					Event::End(_) => count -= 1,
					Event::Eof => return Err(ParseError::UnexpectedEof),
					Event::Text(text) => buffer.extend_from_slice(text.as_ref()),
					Event::CData(cdata) => buffer.extend_from_slice(cdata.as_ref()),
					_ => (),
				}

				self.read_event()?;
			}
		}

		Ok(String::from_utf8(buffer).unwrap())
	}

	pub fn tag<'rdr>(&'rdr self) -> Option<Tag<'src, 'rdr>> {
		self.stack.last().map(|tag| Tag { reader: self, tag })
	}
}

pub struct Tag<'src, 'rdr> {
	reader: &'rdr Reader<'src>,
	tag: &'rdr TagContent<'src>,
}

struct TagContent<'src> {
	tag: BytesStart<'src>,
	empty: bool,
}

impl<'src, 'rdr> Tag<'src, 'rdr> {
	pub fn is_empty(&self) -> bool {
		self.tag.empty
	}

	pub fn local_name(&self) -> LocalName<'_> {
		self.tag.tag.local_name()
	}

	pub fn namespace(&self) -> Option<Namespace<'rdr>> {
		self.reader.resolve_namespace(self.tag.tag.name())
	}

	pub fn attribute(
		&self,
		namespace: Option<Namespace<'_>>,
		local: impl AsRef<[u8]>,
	) -> Option<Cow<'_, str>> {
		self.tag.tag.attributes().find_map(|attr| {
			attr.ok().and_then(|attr| {
				(local.as_ref() == attr.key.local_name().as_ref()
					&& (attr.key.prefix().is_none()
						|| self.reader.resolve_namespace(attr.key) == namespace))
					.then(|| cow_str_from_bytes(attr.value))
			})
		})
	}

	pub fn is_xsi_nil(&self) -> bool {
		self
			.attribute(Some(NS_XSI), b"nil")
			.map(|value| value == "true")
			.unwrap_or_default()
	}

	pub fn xlink_simple_href(&self) -> Option<Cow<'_, str>> {
		self
			.attribute(Some(NS_XLINK), b"type")
			.map(|value| value == "simple")
			.unwrap_or(true)
			.then(|| self.attribute(Some(NS_XLINK), b"href"))
			.flatten()
	}
}

// panics with invalid UTF-8; caller asserts (permissible for Reader and derived
// types since it reads from a source of type str, which is guaranteed to be
// valid) that the source buffer is so.
fn cow_str_from_bytes(bytes: Cow<'_, [u8]>) -> Cow<'_, str> {
	match bytes {
		Cow::Borrowed(s) => Cow::Borrowed(std::str::from_utf8(s).unwrap()),
		Cow::Owned(s) => Cow::Owned(String::from_utf8(s).unwrap()),
	}
}
