use std::collections::HashMap;

use crate::dsl::ast::FunctionDecl;
use crate::engine::cell::DataType;

#[derive(Debug, PartialEq, Clone)]
pub enum Value {
    Number(f64),
    String(String),
    Function(FunctionDecl),
    Void,
}

impl Value {
    pub fn from_data_type(data_type: DataType) -> Self {
        match data_type {
            DataType::Number(n) => Value::Number(n),
            DataType::String(s) => Value::String(s),
            DataType::Empty => Value::Void,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Environment {
    store: HashMap<String, Value>,
    outer: Option<Box<Environment>>,
}

impl Environment {
    pub fn new() -> Self {
        Environment {
            store: HashMap::new(),
            outer: None,
        }
    }

    pub fn new_enclosed(outer: Box<Environment>) -> Self {
        Environment {
            store: HashMap::new(),
            outer: Some(outer),
        }
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        self.store.get(name).or_else(|| {
            self.outer.as_ref().and_then(|outer| outer.get(name))
        })
    }

    pub fn set(&mut self, name: String, value: Value) -> Result<(), String> {
        if self.store.contains_key(&name) {
            self.store.insert(name, value);
            return Ok(());
        }

        if let Some(outer) = &mut self.outer {
            outer.set(name, value)
        } else {
            Err(format!("Undefined variable: {}", name))
        }
    }

    pub fn define(&mut self, name: String, value: Value) {
        self.store.insert(name, value);
    }
}
