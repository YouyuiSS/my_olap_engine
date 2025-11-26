#[derive(Debug, Clone, PartialEq)]
pub enum DataType {
    Number(f64),
    String(String),
    Empty,
}

#[derive(Debug, Clone)]
pub struct Cell {
    pub value: DataType,
    // You can add more properties to a cell, such as formatting, comments, etc.
}

impl Cell {
    pub fn new(value: DataType) -> Self {
        Cell { value }
    }
}
