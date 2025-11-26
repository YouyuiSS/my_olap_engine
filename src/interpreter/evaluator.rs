use crate::dsl::ast::{self, Script};
use crate::engine::cell::{Cell, DataType};
use crate::engine::cube::Cube;
use crate::error::Error;
use crate::interpreter::environment::Environment;
use crate::interpreter::error as interpreter_error;

pub struct Evaluator<'a> {
    cube: &'a mut Cube,
    current_cell_coords: Option<Vec<String>>,
}

impl<'a> Evaluator<'a> {
    pub fn new(cube: &'a mut Cube) -> Self {
        Evaluator {
            cube,
            current_cell_coords: None,
        }
    }

    pub fn eval(&mut self, script: &Script, env: &mut Environment) -> Result<(), Error> {
        for stmt in script {
            self.eval_statement(stmt, env)?;
        }
        Ok(())
    }

    fn eval_statement(
        &mut self,
        stmt: &ast::Statement,
        env: &mut Environment,
    ) -> Result<Option<super::environment::Value>, Error> {
        match stmt {
            ast::Statement::VariableDecl(var_decl) => {
                let value = var_decl
                    .value
                    .as_ref()
                    .map(|expr| self.eval_expression(expr, env))
                    .transpose()?
                    .unwrap_or(super::environment::Value::Void);
                env.define(var_decl.name.clone(), value);
            }
            ast::Statement::Assignment(assignment) => {
                self.eval_assignment(assignment, env)?;
            }
            ast::Statement::FunctionDecl(func_decl) => {
                env.define(
                    func_decl.name.clone(),
                    super::environment::Value::Function(func_decl.clone()),
                );
            }
            ast::Statement::If(if_stmt) => return self.eval_if_statement(if_stmt, env),
            ast::Statement::While(while_stmt) => return self.eval_while_statement(while_stmt, env),
            ast::Statement::CellView(cell_view_stmt) => self.eval_cell_view_statement(cell_view_stmt, env)?,
            ast::Statement::Break => { /* Handled in eval_while_statement */ }
            ast::Statement::Continue => { /* Handled in eval_while_statement */ }
            ast::Statement::Return(expr) => {
                if let Some(expr) = expr {
                    return Ok(Some(self.eval_expression(expr, env)?));
                }
                return Ok(Some(super::environment::Value::Void));
            }
            ast::Statement::Expr(expr) => {
                self.eval_expression(expr, env)?;
            }
            // ... other statement types
            _ => unimplemented!(),
        }
        Ok(None)
    }

    fn eval_assignment(&mut self, assignment: &ast::Assignment, env: &mut Environment) -> Result<(), Error> {
        let value = self.eval_expression(&assignment.value, env)?;
        if assignment.target.parts.len() == 1 {
            let name = assignment.target.parts[0].clone();
            env.set(name, value)?;
        } else if assignment.target.parts.len() == 2
            && assignment.target.parts[0] == "CurCell"
        {
            if let Some(coords) = &self.current_cell_coords {
                let _cell = self.cube.get_cell(coords).cloned().unwrap_or(Cell {
                    value: DataType::Empty,
                });
                let new_value = match assignment.target.parts[1].as_str() {
                    "nvalue" => match value {
                        super::environment::Value::Number(n) => DataType::Number(n),
                        _ => return Err(interpreter_error::Error::TypeMismatch {
                            expected: "Number".to_string(),
                            found: "Other".to_string(),
                        }.into()),
                    },
                    "svalue" => match value {
                        super::environment::Value::String(s) => DataType::String(s),
                        _ => return Err(interpreter_error::Error::TypeMismatch {
                            expected: "String".to_string(),
                            found: "Other".to_string(),
                        }.into()),
                    },
                    _ => return Err(interpreter_error::Error::UnknownProperty(assignment.target.parts[1].clone()).into()),
                };
                self.cube.set_cell(
                    coords.clone(),
                    Cell {
                        value: new_value,
                    },
                );
            }
        }
        Ok(())
    }

    fn eval_cell_view_statement(&mut self, cell_view_stmt: &ast::CellViewStmt, env: &mut Environment) -> Result<(), Error> {
        let _view_name = match self.eval_expression(&cell_view_stmt.arguments[0], env)? {
            super::environment::Value::String(s) => s,
            _ => return Err(interpreter_error::Error::TypeMismatch {
                expected: "String".to_string(),
                found: "Other".to_string(),
            }.into()),
        };

        // For now, we'll just iterate over all the cells in the cube
        // In a real implementation, we would parse the other arguments to determine the view
        let coordinates: Vec<Vec<String>> = self.cube.cells.keys().cloned().collect();
        for coords in coordinates {
            self.current_cell_coords = Some(coords.clone());
            self.eval_block(&cell_view_stmt.body, env)?;
        }
        self.current_cell_coords = None;
        Ok(())
    }

    fn eval_while_statement(
        &mut self,
        while_stmt: &ast::WhileStmt,
        env: &mut Environment,
    ) -> Result<Option<super::environment::Value>, Error> {
        while {
            let condition = self.eval_expression(&while_stmt.condition, env)?;
            self.is_truthy(condition)
        } {
            if let Some(value) = self.eval_block(&while_stmt.body, env)? {
                return Ok(Some(value));
            }
        }
        Ok(None)
    }

    fn eval_if_statement(
        &mut self,
        if_stmt: &ast::IfStmt,
        env: &mut Environment,
    ) -> Result<Option<super::environment::Value>, Error> {
        let condition = self.eval_expression(&if_stmt.condition, env)?;
        if self.is_truthy(condition) {
            return self.eval_block(&if_stmt.body, env);
        } else {
            for else_if_clause in &if_stmt.else_if_clauses {
                let else_if_condition = self.eval_expression(&else_if_clause.condition, env)?;
                if self.is_truthy(else_if_condition) {
                    return self.eval_block(&else_if_clause.body, env);
                }
            }
            if let Some(else_clause) = &if_stmt.else_clause {
                return self.eval_block(else_clause, env);
            }
        }
        Ok(None)
    }

    fn is_truthy(&self, value: super::environment::Value) -> bool {
        match value {
            super::environment::Value::Number(n) => n != 0.0,
            super::environment::Value::String(s) => !s.is_empty(),
            super::environment::Value::Void => false,
            _ => true,
        }
    }

    fn eval_expression(&mut self, expr: &ast::Expression, env: &mut Environment) -> Result<super::environment::Value, Error> {
        match expr {
            ast::Expression::Literal(literal) => match literal {
                ast::Literal::Number(n) => Ok(super::environment::Value::Number(*n)),
                ast::Literal::String(s) => Ok(super::environment::Value::String(s.clone())),
            },
            ast::Expression::Identifier(name) => {
                if let Some(value) = env.get(name) {
                    Ok(value.clone())
                } else {
                    Err(interpreter_error::Error::UndefinedVariable(name.clone()).into())
                }
            }
            ast::Expression::PathIdentifier(path) => {
                if path.parts.len() == 2 && path.parts[0] == "CurCell" {
                    if let Some(coords) = &self.current_cell_coords {
                        if let Some(cell) = self.cube.get_cell(coords) {
                            return Ok(match path.parts[1].as_str() {
                                "nvalue" => match cell.value {
                                    DataType::Number(n) => super::environment::Value::Number(n),
                                    _ => super::environment::Value::Void,
                                },
                                "svalue" => match &cell.value {
                                    DataType::String(s) => super::environment::Value::String(s.clone()),
                                    _ => super::environment::Value::Void,
                                },
                                _ => super::environment::Value::Void,
                            });
                        }
                    }
                }
                Ok(super::environment::Value::Void)
            }
            ast::Expression::BinaryOperation(left, op, right) => {
                let left_val = self.eval_expression(left, env)?;
                let right_val = self.eval_expression(right, env)?;
                self.eval_binary_operation(left_val, *op, right_val)
            }
            ast::Expression::FunctionCall(func_call) => {
                let func = self.eval_expression(&ast::Expression::Identifier(func_call.name.clone()), env)?;
                if let super::environment::Value::Function(func_decl) = func {
                    let mut func_env = Environment::new_enclosed(Box::new(env.clone()));
                    for (param, arg) in func_decl.params.iter().zip(func_call.arguments.iter()) {
                        let arg_val = self.eval_expression(arg, env)?;
                        func_env.define(param.name.clone(), arg_val);
                    }
                    if let Some(return_value) = self.eval_block(&func_decl.body, &mut func_env)? {
                        return Ok(return_value);
                    }
                    return Ok(super::environment::Value::Void);
                }
                Err(interpreter_error::Error::TypeMismatch {
                    expected: "Function".to_string(),
                    found: "Other".to_string(),
                }.into())
            }
            // ... other expression types
            _ => unimplemented!(),
        }
    }

    fn eval_binary_operation(
        &self,
        left: super::environment::Value,
        op: ast::BinaryOp,
        right: super::environment::Value,
    ) -> Result<super::environment::Value, Error> {
        match (left, op, right) {
            (super::environment::Value::Number(l), op, super::environment::Value::Number(r)) => {
                Ok(match op {
                    ast::BinaryOp::Add => super::environment::Value::Number(l + r),
                    ast::BinaryOp::Subtract => super::environment::Value::Number(l - r),
                    ast::BinaryOp::Multiply => super::environment::Value::Number(l * r),
                    ast::BinaryOp::Divide => super::environment::Value::Number(l / r),
                    ast::BinaryOp::IntegerDivide => super::environment::Value::Number((l / r).floor()),
                    ast::BinaryOp::Power => super::environment::Value::Number(l.powf(r)),
                    ast::BinaryOp::Eq => super::environment::Value::Number(if l == r { 1.0 } else { 0.0 }),
                    ast::BinaryOp::Neq => super::environment::Value::Number(if l != r { 1.0 } else { 0.0 }),
                    ast::BinaryOp::Lt => super::environment::Value::Number(if l < r { 1.0 } else { 0.0 }),
                    ast::BinaryOp::Gt => super::environment::Value::Number(if l > r { 1.0 } else { 0.0 }),
                    ast::BinaryOp::Lte => super::environment::Value::Number(if l <= r { 1.0 } else { 0.0 }),
                    ast::BinaryOp::Gte => super::environment::Value::Number(if l >= r { 1.0 } else { 0.0 }),
                    _ => return Err(interpreter_error::Error::TypeMismatch {
                        expected: "Number".to_string(),
                        found: "Other".to_string(),
                    }.into()),
                })
            }
            (super::environment::Value::String(l), op, super::environment::Value::String(r)) => {
                Ok(match op {
                    ast::BinaryOp::Concat => super::environment::Value::String(format!("{}{}", l, r)),
                    ast::BinaryOp::TextEq => super::environment::Value::Number(if l == r { 1.0 } else { 0.0 }),
                    ast::BinaryOp::TextNeq => super::environment::Value::Number(if l != r { 1.0 } else { 0.0 }),
                    ast::BinaryOp::TextLt => super::environment::Value::Number(if l < r { 1.0 } else { 0.0 }),
                    ast::BinaryOp::TextGt => super::environment::Value::Number(if l > r { 1.0 } else { 0.0 }),
                    ast::BinaryOp::TextLte => super::environment::Value::Number(if l <= r { 1.0 } else { 0.0 }),
                    ast::BinaryOp::TextGte => super::environment::Value::Number(if l >= r { 1.0 } else { 0.0 }),
                    _ => return Err(interpreter_error::Error::TypeMismatch {
                        expected: "String".to_string(),
                        found: "Other".to_string(),
                    }.into()),
                })
            }
            (l, ast::BinaryOp::Or, r) => {
                Ok(super::environment::Value::Number(if self.is_truthy(l) || self.is_truthy(r) { 1.0 } else { 0.0 }))
            }
            (l, ast::BinaryOp::And, r) => {
                Ok(super::environment::Value::Number(if self.is_truthy(l) && self.is_truthy(r) { 1.0 } else { 0.0 }))
            }
            (l, _, r) => Err(interpreter_error::Error::TypeMismatch {
                expected: "Matching types".to_string(),
                found: format!("{:?} and {:?}", l, r),
            }.into()),
        }
    }

    fn eval_block(&mut self, stmts: &[ast::Statement], env: &mut Environment) -> Result<Option<super::environment::Value>, Error> {
        for stmt in stmts {
            if let Some(value) = self.eval_statement(stmt, env)? {
                return Ok(Some(value));
            }
        }
        Ok(None)
    }
}
