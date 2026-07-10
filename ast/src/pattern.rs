use crate::Node;
use crate::span::Spanned;

#[derive(Debug, Clone)]
pub struct Pattern<'src> {
	pub is_aggregate: bool,
	pub parts: Box<[Spanned<PatternPart<'src>>]>,
}

#[derive(Debug, Clone)]
pub struct PatternPart<'src>(pub Node<&'src str>, pub Option<Spanned<&'src str>>);

impl<'src> Pattern<'src> {
	pub fn def_tys(&self) -> impl ExactSizeIterator<Item = (Node<&'src str>, Option<Spanned<&'src str>>)> {
		self.parts.iter().map(|part| (part.0, part.1))
	}
}
