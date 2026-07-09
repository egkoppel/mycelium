use crate::span::Spanned;

#[derive(Debug, Copy, Clone)]
pub enum LiteralContent<'src> {
    Bool(bool),
	Nullptr,
	Int(u128),
	Float(f64),
	Str(&'src str),
}

#[derive(Debug, Copy, Clone)]
pub struct Literal<'src> {
	pub content: Spanned<LiteralContent<'src>>,
	pub suffix: Option<Spanned<&'src str>>,
}
