use crate::dsl::ast::{self, Script};
use crate::engine::cell::{Cell, DataType};
use crate::engine::cube::Cube;
use crate::interpreter::environment::Environment;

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

    pub fn eval(&mut self, script: &Script, env: &mut Environment) {
        for stmt in script {
            self.eval_statement(stmt, env);
        }
    }

    fn eval_statement(&mut self, stmt: &ast::Statement, env: &mut Environment) {
        match stmt {
            ast::Statement::VariableDecl(var_decl) => {
                let value = var_decl
                    .value
                    .as_ref()
                    .map(|expr| self.eval_expression(expr, env))
                    .unwrap_or(super::environment::Value::Void);
                env.set(var_decl.name.clone(), value);
            }
            ast::Statement::Assignment(assignment) => self.eval_assignment(assignment, env),
            ast::Statement::If(if_stmt) => self.eval_if_statement(if_stmt, env),
            ast::Statement::While(while_stmt) => self.eval_while_statement(while_stmt, env),
            ast::Statement::CellView(cell_view_stmt) => self.eval_cell_view_statement(cell_view_stmt, env),
            ast::Statement::Break => { /* Handled in eval_while_statement */ }
            ast::Statement::Continue => { /* Handled in eval_while_statement */ }
            ast::Statement::Return(_expr) => {
                // To be implemented
            }
            ast::Statement::Expr(expr) => {
                self.eval_expression(expr, env);
            }
            // ... other statement types
            _ => unimplemented!(),
        }
    }

    fn eval_assignment(&mut self, assignment: &ast::Assignment, env: &mut Environment) {
        dbg!(env);
        let value = self.eval_expression(&assignment.value, env);
        if assignment.target.parts.len() == 1 {
            env.set(assignment.target.parts[0].clone(), value.clone());
        } else if assignment.target.parts.len() == 2
            && assignment.target.parts[0] == "CurCell"
        {
        dbg!(env);
            if let Some(coords) = &self.current_cell_coords {
                let _cell = self.cube.get_cell(coords).cloned().unwrap_or(Cell {
                    value: DataType::Empty,
                });
                let new_value = match assignment.target.parts[1].as_str() {
                    "nvalue" => match value {
                        super::environment::Value::Number(n) => DataType::Number(n),
                        _ => panic!("Type mismatch: cannot assign non-numeric value to nvalue"),
                    },
                    "svalue" => match value {
                        super::environment::Value::String(s) => DataType::String(s),
                        _ => panic!("Type mismatch: cannot assign non-string value to svalue"),
                    },
                    _ => panic!("Unknown property of CurCell: {}", assignment.target.parts[1]),
                };
                self.cube.set_cell(
                    coords.clone(),
                    Cell {
                        value: new_value,
                    },
                );
            }
        }
    }

    fn eval_cell_view_statement(&mut self, cell_view_stmt: &ast::CellViewStmt, env: &mut Environment) {
        let _view_name = match self.eval_expression(&cell_view_stmt.arguments[0], env) {
            super::environment::Value::String(s) => s,
            _ => panic!("CellView name must be a string"),
        };

        // For now, we'll just iterate over all the cells in the cube
        // In a real implementation, we would parse the other arguments to determine the view
        let coordinates: Vec<Vec<String>> = self.cube.cells.keys().cloned().collect();
        for coords in coordinates {
            self.current_cell_coords = Some(coords.clone());
            self.eval(&cell_view_stmt.body, env);
        }
        self.current_cell_coords = None;
    }

    fn eval_while_statement(&mut self, while_stmt: &ast::WhileStmt, env: &mut Environment) {
        while {
            let condition = self.eval_expression(&while_stmt.condition, env);
            self.is_truthy(condition)
        } {
            self.eval(&while_stmt.body, env);
        }
    }

    fn eval_if_statement(&mut self, if_stmt: &ast::IfStmt, env: &mut Environment) {
        let condition = self.eval_expression(&if_stmt.condition, env);
        if self.is_truthy(condition) {
            self.eval(&if_stmt.body, env);
        } else {
            for else_if_clause in &if_stmt.else_if_clauses {
                let else_if_condition = self.eval_expression(&else_if_clause.condition, env);
                if self.is_truthy(else_if_condition) {
                    self.eval(&else_if_clause.body, env);
                    return;
                }
            }
            if let Some(else_clause) = &if_stmt.else_clause {
                self.eval(else_clause, env);
            }
        }
    }

    fn is_truthy(&self, value: super::environment::Value) -> bool {
        match value {
            super::environment::Value::Number(n) => n != 0.0,
            super::environment::Value::String(s) => !s.is_empty(),
            super::environment::Value::Void => false,
            _ => true,
        }
    }

    fn eval_expression(&mut self, expr: &ast::Expression, env: &mut Environment) -> super::environment::Value {
        match expr {
            ast::Expression::Literal(literal) => match literal {
                ast::Literal::Number(n) => super::environment::Value::Number(*n),
                ast::Literal::String(s) => super::environment::Value::String(s.clone()),
            },
            ast::Expression::Identifier(name) => env.get(name).cloned().unwrap_or(super::environment::Value::Void),
            ast::Expression::PathIdentifier(path) => {
                if path.parts.len() == 2 && path.parts[0] == "CurCell" {
                    if let Some(coords) = &self.current_cell_coords {
                        if let Some(cell) = self.cube.get_cell(coords) {
                            return match path.parts[1].as_str() {
                                "nvalue" => match cell.value {
                                    DataType::Number(n) => super::environment::Value::Number(n),
                                    _ => super::environment::Value::Void,
                                },
                                "svalue" => match &cell.value {
                                    DataType::String(s) => super::environment::Value::String(s.clone()),
                                    _ => super::environment::Value::Void,
                                },
                                _ => super::environment::Value::Void,
                            };
                        }
                    }
                }
                super::environment::Value::Void
            }
            ast::Expression::BinaryOperation(left, op, right) => {
                let left_val = self.eval_expression(left, env);
                let right_val = self.eval_expression(right, env);
                self.eval_binary_operation(left_val, *op, right_val)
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
    ) -> super::environment::Value {
        match (left, op, right) {
            (super::environment::Value::Number(l), op, super::environment::Value::Number(r)) => {
                match op {
                    ast::BinaryOp::Add => super::environment::Value::Number(l + r),
                    ast::BinaryOp::Subtract => super::environment::Value::Number(l - r),
                    ast::BinaryOp::Multiply => super::environment::Value::Number(l * r),
                    ast::BinaryOp::Divide => super::environment::Value::Number(l / r),
                    // ... other numeric operations
                    _ => unimplemented!(),
                }
            }
            // ... other binary operations
            _ => unimplemented!(),
        }
    }
}
