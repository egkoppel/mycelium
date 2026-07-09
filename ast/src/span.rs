use std::fmt;
use std::ops::Range;

pub type Spanned<T> = chumsky::span::Spanned<T, Span>;

#[derive(Debug, Clone, Copy)]
pub struct Span {
	pub start: usize,
	pub end: usize,
	pub file: usize,
}

impl Span {
	pub fn dangling() -> Self {
		Self {
			start: 0,
			end: 0,
			file: 0,
		}
	}
}

impl fmt::Display for Span {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		todo!()
	}
}

impl chumsky::span::Span for Span {
	type Context = usize;
	type Offset = usize;

	fn new(context: Self::Context, range: Range<Self::Offset>) -> Self {
		Self {
			start: range.start,
			end: range.end,
			file: context,
		}
	}

	fn context(&self) -> Self::Context {
		self.file
	}

	fn start(&self) -> Self::Offset {
		self.start
	}

	fn end(&self) -> Self::Offset {
		self.end
	}
}

impl<T> chumsky::span::WrappingSpan<T> for Span {
	type Spanned = Spanned<T>;

	fn make_wrapped(self, inner: T) -> Self::Spanned {
		Spanned {
			inner,
			span: self,
		}
	}

	fn inner_of(spanned: &Self::Spanned) -> &T {
		&spanned.inner
	}

	fn span_of(spanned: &Self::Spanned) -> &Self {
		&spanned.span
	}
}

impl ariadne::Span for Span {
	type SourceId = usize;

	fn source(&self) -> &Self::SourceId {
		&self.file
	}

	fn start(&self) -> usize {
		self.start
	}

	fn end(&self) -> usize {
		self.end
	}
}

impl ariadne::Span for &Span {
	type SourceId = usize;

	fn source(&self) -> &Self::SourceId {
		&self.file
	}

	fn start(&self) -> usize {
		self.start
	}

	fn end(&self) -> usize {
		self.end
	}
}