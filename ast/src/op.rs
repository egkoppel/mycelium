use derive_more::Display;

#[derive(Debug, Display, Copy, Clone)]
pub enum Binop {
	#[display("+")]
	Add,
	#[display("-")]
	Sub,
	#[display("*")]
	Mul,
	#[display("/")]
	Div,
	#[display("%")]
	Rem,
	#[display(">")]
	Greater,
	#[display("<")]
	Less,
	#[display(">=")]
	Ge,
	#[display("<=")]
	Le,
	#[display("==")]
	Eq,
	#[display("!=")]
	Ne,
	#[display("=")]
	Assign,
	#[display("+=")]
	AddAssign,
	#[display("-=")]
	SubAssign,
	#[display("*=")]
	MulAssign,
	#[display("/=")]
	DivAssign,
	#[display("%=")]
	RemAssign,
	#[display("<<")]
	LeftShift,
	#[display(">>")]
	RightShift,
	#[display(".")]
	MemberAccess,
	#[display("~")]
	PointerOffset,
	#[display("&&")]
	And,
	#[display("||")]
	Or,
	#[display("&")]
	Mask,
	#[display("|")]
	Set,
}

#[derive(Debug, Display, Copy, Clone)]
pub enum UnaryOp {
	#[display("!")]
	Not,
	#[display("-")]
	Neg,
	#[display("*")]
	Deref,
	#[display("&")]
	Ref,
	#[display("&mut")]
	RefMut,
	#[display("@")]
	Addr,
	#[display("@mut")]
	AddrMut,
}
