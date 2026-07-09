use std::collections::HashMap;
use std::path::Path;
use inkwell::basic_block::BasicBlock;
use inkwell::context::Context;
use inkwell::{AddressSpace, OptimizationLevel};
use inkwell::passes::PassBuilderOptions;
use inkwell::targets::{CodeModel, FileType, InitializationConfig, RelocMode, Target, TargetMachine};
use inkwell::types::BasicType;
use ast::expr::Expr;
use resolve::{DefId, DefTable};
use typeck::{IntTy, TypeTable};
use inkwell::values::{BasicValue, InstructionOpcode, PointerValue};
use ast::literal::LiteralContent;
use ast::op;

pub fn codegen(ast: &[ast::Node<Expr>], type_table: &TypeTable, defs: &DefTable, output: &Path) {
	let mut alloca_map = HashMap::new();

	let context = Context::create();

	let module = context.create_module("main");

	let start_fn_ty = context.void_type().fn_type(&[], false);
	let function = module.add_function("_start", start_fn_ty, None);
	let entry_bb = context.append_basic_block(function, "entry");

	for expr in ast {
		codegen_expr(expr, &context, entry_bb, type_table, defs, &mut alloca_map);
	}

	{
		let builder = context.create_builder();
		builder.position_at_end(entry_bb);
		builder.build_return(None).unwrap();
	}

	Target::initialize_all(&InitializationConfig::default());
	let target_triple = TargetMachine::get_default_triple();
	let target = Target::from_triple(&target_triple).unwrap();
	let target_machine = target.create_target_machine(
		&target_triple,
		"generic",
		"",
		OptimizationLevel::None,
		RelocMode::Default,
		CodeModel::Default,
	).expect("failed to create target machine");

	module.run_passes("default<O0>", &target_machine, PassBuilderOptions::create())
	      .expect("failed to run passes");

	module.print_to_stderr();

	target_machine.write_to_file(&module, FileType::Assembly, output)
	              .expect("failed to generate asm");
}

fn codegen_expr<'ctx>(expr: &ast::Node<Expr>, context: &'ctx Context, bb: BasicBlock, type_table: &TypeTable, defs: &DefTable, alloca_map: &mut HashMap<DefId, PointerValue<'ctx>>) -> Option<inkwell::values::BasicValueEnum<'ctx>> {
	let builder = context.create_builder();
	builder.position_at_end(bb);

	match &expr.inner {
		Expr::BinOp { op, lhs, rhs } => {
			let lhs_codegen = codegen_expr(lhs, context, bb, type_table, defs, alloca_map);
			let rhs_codegen = codegen_expr(rhs, context, bb, type_table, defs, alloca_map);

			if let Some(lhs_codegen) = lhs_codegen && let Some(rhs_codegen) = rhs_codegen {
				let ty = type_table.get_node_ty(expr.id).expect("typeck didn't resolve ty");
				Some(builder.build_binop(
					to_binop(op.inner, ty),
					lhs_codegen,
					rhs_codegen,
					""
				).unwrap())
			} else { None }
		},
		Expr::UnaryOp { .. } => todo!(),
		Expr::Literal(lit) => {
			match &lit.content.inner {
				LiteralContent::Bool(val) => Some(context.bool_type().const_int(*val as u64, false).as_basic_value_enum()),
				LiteralContent::Nullptr => Some(context.ptr_type(AddressSpace::default()).const_null().as_basic_value_enum()),
				LiteralContent::Int(val) => {
					let ty = to_ty(type_table.get_node_ty(expr.id).expect("typeck didn't resolve ty"), context);
					let val = ty.into_int_type().const_int_arbitrary_precision(&[*val as u64, (*val >> 64) as u64]);
					Some(val.as_basic_value_enum())
				}
				LiteralContent::Float(val) => todo!(),
				LiteralContent::Str(val) => {
					let global = builder.build_global_string_ptr(*val, "").unwrap();
					let ptr = global.as_pointer_value();
					Some(ptr.as_basic_value_enum())
				}
			}
		}
		Expr::Ident(ident) => {
			let ty = to_ty(type_table.get_node_ty(expr.id).expect("typeck didn't resolve ty"), context);
			let def_id = defs.get_defid(expr.id).expect("resolve didn't resolve ident");
			let alloca = *alloca_map.get(&def_id).expect("alloca doesn't exist for this DefId");
			Some(builder.build_load(ty, alloca, *ident).unwrap())
		},
		Expr::Binding { name, expr: init_expr, .. } => {
			// ignore variables of unit type
			if let Some(initializer) = codegen_expr(init_expr, context, bb, type_table, defs, alloca_map) {
				let def_id = defs.get_defid(expr.id).expect("resolve didn't resolve binding");
				let ty = to_ty(type_table.get_node_ty(init_expr.id).expect("typeck didn't resolve ty"), context);
				let alloca = builder.build_alloca(ty, name.inner).unwrap();
				alloca_map.insert(def_id, alloca);
				builder.build_store(
					alloca,
					initializer,
				).unwrap();
			}

			None
		}
	}
}

fn to_ty(ty: typeck::Ty, ctx: &Context) -> inkwell::types::BasicTypeEnum<'_> {
	match ty {
		typeck::Ty::Int(IntTy::I32 | IntTy::U32) => ctx.i32_type().as_basic_type_enum(),
		typeck::Ty::Int(IntTy::I64 | IntTy::U64) => ctx.i64_type().as_basic_type_enum(),
		typeck::Ty::Bool => ctx.bool_type().as_basic_type_enum(),
		_ => unimplemented!(),
	}
}

fn to_binop(binop: op::Binop, ty: typeck::Ty) -> InstructionOpcode {
	match (ty, binop) {
		(typeck::Ty::Int(_), op::Binop::Add) => InstructionOpcode::Add,
		(typeck::Ty::Int(_), op::Binop::Sub) => InstructionOpcode::Sub,
		(typeck::Ty::Int(_), op::Binop::Mul) => InstructionOpcode::Mul,
		(typeck::Ty::Int(IntTy::I32 | IntTy::I64), op::Binop::Div) => InstructionOpcode::SDiv,
		(typeck::Ty::Int(IntTy::U32 | IntTy::U64), op::Binop::Div) => InstructionOpcode::UDiv,
		(typeck::Ty::Int(IntTy::I32 | IntTy::I64), op::Binop::Rem) => InstructionOpcode::SRem,
		(typeck::Ty::Int(IntTy::U32 | IntTy::U64), op::Binop::Rem) => InstructionOpcode::SDiv,
		_ => todo!(),
	}
}
