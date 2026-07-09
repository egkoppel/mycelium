use chumsky::input::{MapExtra, SliceInput, StrInput};
use chumsky::prelude::*;
use crate::span::Span;

#[derive(Debug)]
pub enum Intrinsic<'src> {
	Ty(&'src str),
	FnCall(&'src str),
}

pub fn intrinsic<'src, I>() -> impl Parser<'src, I, Intrinsic<'src>, extra::Err<Rich<'src, char, Span>>>
where I: SliceInput<'src, Span = Span, Token = char, Slice = &'src str> + StrInput<'src>,
{
	just("@").ignore_then(text::ascii::ident()).then(just("()").or_not())
			.map(|(ident, fn_call)| if fn_call.is_some() { Intrinsic::FnCall(ident) } else { Intrinsic::Ty(ident) })
			.labelled("intrinsic")
}
