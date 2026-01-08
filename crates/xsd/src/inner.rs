pub trait Extends<T> {
	fn into_base(self) -> T;
	fn base_ref(&self) -> &T;
}

pub trait Inner {
	type Inner;

	fn into_inner(self) -> Option<Self::Inner>;
	fn inner_ref(&self) -> Option<&Self::Inner>;
}

impl<T: Inner> Inner for Option<T> {
	type Inner = <T as Inner>::Inner;

	fn into_inner(self) -> Option<Self::Inner> {
		self.and_then(|inner| inner.into_inner())
	}

	fn inner_ref(&self) -> Option<&Self::Inner> {
		self.as_ref().and_then(|inner| inner.inner_ref())
	}
}

impl<T: Inner> Inner for Box<T> {
	type Inner = <T as Inner>::Inner;

	fn into_inner(self) -> Option<Self::Inner> {
		let inner: T = *self;
		inner.into_inner()
	}

	fn inner_ref(&self) -> Option<&Self::Inner> {
		self.as_ref().inner_ref()
	}
}

impl<T> Inner for Vec<T> {
	type Inner = Self;

	fn into_inner(self) -> Option<Self> {
		Some(self)
	}

	fn inner_ref(&self) -> Option<&Self> {
		Some(&self)
	}
}

#[macro_export]
macro_rules! impl_simple_inner {
	( $t:ty ) => {
		const _: () = {
			extern crate redpoint_xsd as _runtime;
			use _runtime::Inner;
	_runtime::impl_simple_inner!(in $t);
		};
	};

	( in $t:ty ) => {
		impl Inner for $t {
			type Inner = Self;

			fn into_inner(self) -> Option<Self> {
				Some(self)
			}

			fn inner_ref(&self) -> Option<&Self> {
				Some(&self)
			}
		}
	};
}

impl_simple_inner!(in bool);
impl_simple_inner!(in usize);
impl_simple_inner!(in isize);
impl_simple_inner!(in f64);
impl_simple_inner!(in String);
