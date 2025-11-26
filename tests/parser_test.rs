use my_olap_engine::dsl::parser;

#[test]
fn test_parse_variable_declaration() {
    let script = "Number a = 1;";
    let ast = parser::parse(script).unwrap();
    assert_eq!(ast.len(), 1);
}
