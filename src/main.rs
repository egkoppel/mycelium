use std::path::Path;
use chumsky::Parser;
use ariadne::{sources, Color, Label, Report, ReportKind};
use chumsky::input::Input;
use typeck::ErrorTy;

fn main() {
    driver();
}

fn driver() {
    let src_name = std::env::args().nth(1).unwrap();
    let src = std::fs::read_to_string(&src_name).unwrap();

    let spanned_src = (&src).map_span(|span| ast::span::Span {
        start: span.start,
        end: span.end,
        file: 0,
    });

    let (ast, parse_errors) = parser::file().parse(spanned_src).into_output_errors();

    if let Some(ast) = ast {
        println!("{ast:#?}");

        let (defs, resolve_errors) = resolve::resolve(&ast);

        for error in resolve_errors {
            let _ = Report::build(ReportKind::Error, &error.span)
                    .with_code("2")
                    .with_message("unknown binding")
                    .with_label(
                        Label::new(&error.span)
                                .with_message("unknown binding")
                                .with_color(Color::Red),
                    )
                    .finish()
                    .eprint(sources([(0, &src)]));
        }

        println!("{defs:#?}");

        let (type_table, type_errors) = typeck::typeck(&ast, &defs);

        println!("{type_table:#?}");

        for error in type_errors {
            let report = Report::build(ReportKind::Error, error.span)
                    .with_code("2")
                    .with_message(error.ty.to_string());

            let report = match error.ty {
                ErrorTy::Mismatched { expected_ty, found_ty, expected_span, found_span } => {
                    report.with_label(
                        Label::new(expected_span)
                                .with_message(format!("has type {expected_ty}"))
                    ).with_label(
                        Label::new(found_span)
                                .with_message(format!("has type {found_ty}"))
                    )
                },
                ErrorTy::AssignNotPattern { expected_pattern, not_pattern } => {
                    report.with_label(
                        Label::new(expected_pattern)
                                .with_message("this is a pattern binding")
                    ).with_label(
                        Label::new(not_pattern)
                                .with_message("this expression does not evaluate to an aggregate")
                    )
                },
                ErrorTy::AssignPatternWrongCount { expected_pattern, expected_count, bad_pattern, bad_count } => {
                    report.with_label(
                        Label::new(expected_pattern)
                                .with_message(format!("this pattern has {expected_count} elements"))
                    ).with_label(
                        Label::new(bad_pattern)
                                .with_message(format!("this expression has {bad_count} elements"))
                    )
                },
                ErrorTy::FailedInference => {
                    report.with_label(
                        Label::new(error.span)
                                .with_message(error.ty.to_string())
                                .with_color(Color::Red)
                    )
                }
            };

            let _ = report.finish()
                  .eprint(sources([(0, &src)]));
        }

        codegen_llvm::codegen(&ast, &type_table, &defs, Path::new("output.s"));
    }

    for error in parse_errors {
        let _ = Report::build(ReportKind::Error, error.span())
                .with_code("1")
                .with_message(error.to_string())
                .with_label(
                    Label::new(error.span())
                            .with_message(error.to_string())
                            .with_color(Color::Red),
                )
                .finish()
                .eprint(sources([(0, &src)]));
    }
}
