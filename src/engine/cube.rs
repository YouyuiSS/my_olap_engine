use std::collections::HashMap;
use crate::engine::cell::Cell;

pub struct Cube {
    pub name: String,
    pub dimensions: Vec<Dimension>,
    pub cells: HashMap<Vec<String>, Cell>,
}

pub struct Dimension {
    pub name: String,
    pub members: Vec<Member>,
}

pub struct Member {
    pub name: String,
    // You can add more properties to a member, such as weight, parent, etc.
}

impl Cube {
    pub fn new(name: String) -> Self {
        Cube {
            name,
            dimensions: vec![],
            cells: HashMap::new(),
        }
    }

    pub fn add_dimension(&mut self, dimension: Dimension) {
        self.dimensions.push(dimension);
    }

    pub fn get_cell(&self, coordinates: &[String]) -> Option<&Cell> {
        self.cells.get(coordinates)
    }

    pub fn set_cell(&mut self, coordinates: Vec<String>, cell: Cell) {
        self.cells.insert(coordinates, cell);
    }
}
