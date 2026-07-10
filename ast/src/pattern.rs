use crate::Node;
use crate::span::Spanned;

#[derive(Debug, Clone)]
pub struct Pattern<'src> {
	pub ident: Node<&'src str>,
	pub ty: Option<Spanned<&'src str>>,
}

impl<'src> Pattern<'src> {
	pub fn def_tys(&self) -> impl Iterator<Item = (Node<&'src str>, Option<Spanned<&'src str>>)> {
		std::iter::once((self.ident, self.ty))
	}
}
