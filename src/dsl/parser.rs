use pest::iterators::{Pair, Pairs};
use pest::pratt_parser::PrattParser;
use pest::Parser;
use pest_derive::Parser;

use crate::dsl::ast::{self, BinaryOp, Expression, Literal, PathIdentifier, Statement, Type, UnaryOp};

#[derive(Parser)]
#[grammar = "dsl/grammar.pest"]
pub struct DSLParser;

lazy_static::lazy_static! {
    static ref PRATT_PARSER: PrattParser<Rule> = {
        use pest::pratt_parser::{Assoc::*, Op};
        use Rule::*;

        PrattParser::new()
            .op(Op::infix(op_or, Left))
            .op(Op::infix(op_and, Left))
            .op(Op::infix(eq, Left) | Op::infix(neq, Left) | Op::infix(lt, Left) | Op::infix(gt, Left) | Op::infix(lte, Left) | Op::infix(gte, Left) | Op::infix(text_eq, Left) | Op::infix(text_neq, Left) | Op::infix(text_lt, Left) | Op::infix(text_gt, Left) | Op::infix(text_lte, Left) | Op::infix(text_gte, Left))
            .op(Op::infix(op_add_sub, Left))
            .op(Op::infix(op_mul_div, Left))
            .op(Op::infix(op_power, Right))
            .op(Op::prefix(op_not) | Op::prefix(op_minus))
    };
}

use crate::error::Error;

pub fn parse(input: &str) -> Result<ast::Script, Error> {
    let mut pairs = DSLParser::parse(Rule::script, input)?;
    let script_pair = pairs.next().unwrap();
    let mut script = vec![];
    for pair in script_pair.into_inner() {
        if pair.as_rule() == Rule::statement {
            script.push(parse_statement(pair));
        }
    }
    Ok(script)
}

fn parse_statement(pair: Pair<Rule>) -> Statement {
    let inner = pair.into_inner().next().unwrap();
    match inner.as_rule() {
        Rule::function_decl_stmt => parse_function_decl(inner),
        Rule::variable_decl_stmt => parse_variable_decl(inner),
        Rule::assignment_stmt => parse_assignment(inner),
        Rule::if_stmt => parse_if_stmt(inner),
        Rule::while_stmt => parse_while_stmt(inner),
        Rule::cell_view_stmt => parse_cell_view_stmt(inner),
        Rule::break_stmt => Statement::Break,
        Rule::continue_stmt => Statement::Continue,
        Rule::return_stmt => parse_return_stmt(inner),
        Rule::import_stmt => parse_import_stmt(inner),
        Rule::expr_stmt => Statement::Expr(parse_expression(inner.into_inner())),
        _ => unimplemented!("Statement type not yet implemented: {:?}", inner.as_rule()),
    }
}

fn parse_function_decl(pair: Pair<Rule>) -> Statement {
    let mut inner = pair.into_inner();
    let return_type = parse_type(inner.next().unwrap());
    let name = inner.next().unwrap().as_str().to_string();
    let mut params = vec![];
    let mut body = vec![];

    for part in inner {
        match part.as_rule() {
            Rule::parameter_list => {
                for param_pair in part.into_inner() {
                    let mut param_inner = param_pair.into_inner();
                    let type_name = parse_type(param_inner.next().unwrap());
                    let name = param_inner.next().unwrap().as_str().to_string();
                    params.push(ast::Parameter { type_name, name });
                }
            }
            Rule::statement => body.push(parse_statement(part)),
            _ => (),
        }
    }

    Statement::FunctionDecl(ast::FunctionDecl {
        return_type,
        name,
        params,
        body,
    })
}

fn parse_if_stmt(pair: Pair<Rule>) -> Statement {
    let mut inner = pair.into_inner();
    let condition = parse_expression(inner.next().unwrap().into_inner());
    let mut body = vec![];
    let mut else_if_clauses = vec![];
    let mut else_clause = None;

    for stmt_part in inner {
        match stmt_part.as_rule() {
            Rule::statement => body.push(parse_statement(stmt_part)),
            Rule::K_ELSEIF => {
                let mut else_if_inner = stmt_part.into_inner();
                let else_if_condition = parse_expression(else_if_inner.next().unwrap().into_inner());
                let mut else_if_body = vec![];
                for else_if_stmt in else_if_inner {
                    if else_if_stmt.as_rule() == Rule::statement {
                        else_if_body.push(parse_statement(else_if_stmt));
                    }
                }
                else_if_clauses.push(ast::ElseIfClause {
                    condition: else_if_condition,
                    body: else_if_body,
                });
            }
            Rule::K_ELSE => {
                let mut else_body = vec![];
                for else_stmt in stmt_part.into_inner() {
                    if else_stmt.as_rule() == Rule::statement {
                        else_body.push(parse_statement(else_stmt));
                    }
                }
                else_clause = Some(else_body);
            }
            _ => (),
        }
    }

    Statement::If(ast::IfStmt {
        condition,
        body,
        else_if_clauses,
        else_clause,
    })
}

fn parse_while_stmt(pair: Pair<Rule>) -> Statement {
    let mut inner = pair.into_inner();
    let condition = parse_expression(inner.next().unwrap().into_inner());
    let mut body = vec![];
    for stmt in inner {
        if stmt.as_rule() == Rule::statement {
            body.push(parse_statement(stmt));
        }
    }
    Statement::While(ast::WhileStmt { condition, body })
}

fn parse_cell_view_stmt(pair: Pair<Rule>) -> Statement {
    let mut inner = pair.into_inner();
    let arguments = inner
        .next()
        .unwrap()
        .into_inner()
        .map(|arg| parse_expression(arg.into_inner()))
        .collect();
    let mut body = vec![];
    for stmt in inner {
        if stmt.as_rule() == Rule::statement {
            body.push(parse_statement(stmt));
        }
    }
    Statement::CellView(ast::CellViewStmt { arguments, body })
}

fn parse_return_stmt(pair: Pair<Rule>) -> Statement {
    let expression = pair
        .into_inner()
        .next()
        .map(|p| parse_expression(p.into_inner()));
    Statement::Return(expression)
}

fn parse_import_stmt(pair: Pair<Rule>) -> Statement {
    let mut inner = pair.into_inner();
    let path = inner.next().unwrap().into_inner().next().unwrap().as_str().to_string();
    let alias = inner.next().unwrap().as_str().to_string();
    Statement::Import(ast::ImportStmt { path, alias })
}

fn parse_variable_decl(pair: Pair<Rule>) -> Statement {
    let mut inner = pair.into_inner();
    let type_name = parse_type(inner.next().unwrap());
    let name = inner.next().unwrap().as_str().to_string();
    let value = inner.next().map(|p| parse_expression(p.into_inner()));

    Statement::VariableDecl(ast::VariableDecl {
        type_name,
        name,
        value,
    })
}

fn parse_assignment(pair: Pair<Rule>) -> Statement {
    let mut inner = pair.into_inner();
    let target_pair = inner.next().unwrap();
    let target = match target_pair.as_rule() {
        Rule::path_identifier => parse_path_identifier(target_pair),
        Rule::identifier => PathIdentifier {
            parts: vec![target_pair.as_str().to_string()],
        },
        _ => unreachable!(),
    };
    let value = parse_expression(inner.next().unwrap().into_inner());

    Statement::Assignment(ast::Assignment { target, value })
}


fn parse_expression(pairs: Pairs<Rule>) -> Expression {
    PRATT_PARSER
        .map_primary(|primary| match primary.as_rule() {
            Rule::number_literal => {
                Expression::Literal(Literal::Number(primary.as_str().parse().unwrap()))
            }
            Rule::string_literal => Expression::Literal(Literal::String(
                primary.into_inner().next().unwrap().as_str().to_string(),
            )),
            Rule::identifier => Expression::Identifier(primary.as_str().to_string()),
            Rule::path_identifier => {
                Expression::PathIdentifier(parse_path_identifier(primary))
            }
            Rule::function_call => parse_function_call(primary),
            Rule::array_access => parse_array_access(primary),
            Rule::array_literal => parse_array_literal(primary),
            Rule::dim_member_mapping => parse_dim_member_mapping(primary),
            Rule::expression => parse_expression(primary.into_inner()), // for parenthesized expressions
            _ => parse_expression(primary.into_inner()),
        })
        .map_infix(|lhs, op, rhs| {
            let op = match op.as_rule() {
                Rule::op_add_sub => match op.as_str() {
                    "+" => BinaryOp::Add,
                    "-" => BinaryOp::Subtract,
                    "|" => BinaryOp::Concat,
                    _ => unreachable!(),
                },
                Rule::op_mul_div => match op.as_str() {
                    "*" => BinaryOp::Multiply,
                    "/" => BinaryOp::Divide,
                    "\\" => BinaryOp::IntegerDivide,
                    _ => unreachable!(),
                },
                Rule::op_power => BinaryOp::Power,
                Rule::op_or => BinaryOp::Or,
                Rule::op_and => BinaryOp::And,
                Rule::eq => BinaryOp::Eq,
                Rule::neq => BinaryOp::Neq,
                Rule::lt => BinaryOp::Lt,
                Rule::gt => BinaryOp::Gt,
                Rule::lte => BinaryOp::Lte,
                Rule::gte => BinaryOp::Gte,
                Rule::text_eq => BinaryOp::TextEq,
                Rule::text_neq => BinaryOp::TextNeq,
                Rule::text_lt => BinaryOp::TextLt,
                Rule::text_gt => BinaryOp::TextGt,
                Rule::text_lte => BinaryOp::TextLte,
                Rule::text_gte => BinaryOp::TextGte,
                _ => unreachable!(),
            };
            Expression::BinaryOperation(Box::new(lhs), op, Box::new(rhs))
        })
        .map_prefix(|op, rhs| {
            let op = match op.as_rule() {
                Rule::op_not => UnaryOp::Not,
                Rule::op_minus => UnaryOp::Negate,
                _ => unreachable!(),
            };
            Expression::UnaryOperation(op, Box::new(rhs))
        })
        .parse(pairs)
}

fn parse_type(pair: Pair<Rule>) -> Type {
    match pair.as_str() {
        "String" => Type::String,
        "Number" => Type::Number,
        "Void" => Type::Void,
        "Var" => Type::Var,
        _ => unreachable!(),
    }
}

fn parse_path_identifier(pair: Pair<Rule>) -> PathIdentifier {
    let mut parts = vec![];
    for part in pair.into_inner() {
        parts.push(part.as_str().to_string());
    }
    PathIdentifier { parts }
}

fn parse_function_call(pair: Pair<Rule>) -> Expression {
    let mut inner = pair.into_inner();
    let name = inner.next().unwrap().as_str().to_string();
    let arguments = inner
        .next()
        .map(|args| {
            args.into_inner()
                .map(|arg| parse_expression(arg.into_inner()))
                .collect()
        })
        .unwrap_or_else(Vec::new);
    Expression::FunctionCall(ast::FunctionCall { name, arguments })
}

fn parse_array_access(pair: Pair<Rule>) -> Expression {
    let mut inner = pair.into_inner();
    let array = inner.next().unwrap().as_str().to_string();
    let index = Box::new(parse_expression(inner.next().unwrap().into_inner()));
    Expression::ArrayAccess(ast::ArrayAccess { array, index })
}

fn parse_array_literal(pair: Pair<Rule>) -> Expression {
    let elements = pair
        .into_inner()
        .map(|expr| parse_expression(expr.into_inner()))
        .collect();
    Expression::ArrayLiteral(elements)
}

fn parse_dim_member_mapping(pair: Pair<Rule>) -> Expression {
    let mut inner = pair.into_inner();
    let dimension = inner.next().unwrap().into_inner().next().unwrap().as_str().to_string();
    let member = Box::new(parse_expression(inner.next().unwrap().into_inner()));
    Expression::DimMemberMapping(ast::DimMemberMapping { dimension, member })
}
