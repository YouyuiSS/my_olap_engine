use my_olap_engine::dsl::parser;
use my_olap_engine::engine::cube::Cube;
use my_olap_engine::interpreter::environment::Environment;
use my_olap_engine::interpreter::evaluator::Evaluator;

fn main() -> Result<(), my_olap_engine::error::Error> {
    let script = r#"
        Number a = 1;
        a = 2;
        Number Function add(Number a, Number b)
            Return a + b;
        End;
        Number result = add(a, 2);
    "#;
    let ast = parser::parse(script)?;
    let mut cube = Cube::new("test".to_string());
    let mut env = Environment::new();
    let mut evaluator = Evaluator::new(&mut cube);
    evaluator.eval(&ast, &mut env)?;
    Ok(())
}
