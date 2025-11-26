use my_olap_engine::dsl::parser;
use my_olap_engine::engine::cube::Cube;
use my_olap_engine::interpreter::environment::{Environment, Value};
use my_olap_engine::interpreter::evaluator::Evaluator;

#[test]
fn test_interpret_variable_declaration() {
    let script = "Number a = 1;";
    let ast = parser::parse(script).unwrap();
    let mut cube = Cube::new("test".to_string());
    let mut env = Environment::new();
    let mut evaluator = Evaluator::new(&mut cube);
    evaluator.eval(&ast, &mut env).unwrap();
    let a = env.get("a").unwrap();
    assert_eq!(*a, my_olap_engine::interpreter::environment::Value::Number(1.0));
}

#[test]
fn test_interpret_assignment() {
    let script = r#"
        Number a = 1;
        a = 2;
    "#;
    let ast = parser::parse(script).unwrap();
    let mut cube = Cube::new("test".to_string());
    let mut env = Environment::new();
    let mut evaluator = Evaluator::new(&mut cube);
    evaluator.eval(&ast, &mut env).unwrap();
    let a = env.get("a").unwrap();
    assert_eq!(*a, my_olap_engine::interpreter::environment::Value::Number(2.0));
}

#[test]
fn test_interpret_cell_view() {
    let script = r#"
        CellView("test");
            CurCell.nvalue = 10;
        End;
    "#;
    let ast = parser::parse(script).unwrap();
    let mut cube = Cube::new("test".to_string());
    cube.add_dimension(my_olap_engine::engine::cube::Dimension {
        name: "dim1".to_string(),
        members: vec![my_olap_engine::engine::cube::Member {
            name: "mem1".to_string(),
        }],
    });
    cube.set_cell(
        vec!["mem1".to_string()],
        my_olap_engine::engine::cell::Cell {
            value: my_olap_engine::engine::cell::DataType::Number(0.0),
        },
    );
    let mut env = Environment::new();
    let mut evaluator = Evaluator::new(&mut cube);
    evaluator.eval(&ast, &mut env).unwrap();
    let cell = cube.get_cell(&vec!["mem1".to_string()]).unwrap();
    assert_eq!(cell.value, my_olap_engine::engine::cell::DataType::Number(10.0));
}

#[test]
fn test_interpret_function_call() {
    let script = r#"
        Number Function add(Number a, Number b);
            Return a + b;
        End;
        Number result = add(1, 2);
    "#;
    let ast = parser::parse(script).unwrap();
    let mut cube = Cube::new("test".to_string());
    let mut env = Environment::new();
    let mut evaluator = Evaluator::new(&mut cube);
    evaluator.eval(&ast, &mut env).unwrap();
    let result = env.get("result").unwrap();
    assert_eq!(*result, my_olap_engine::interpreter::environment::Value::Number(3.0));
}
