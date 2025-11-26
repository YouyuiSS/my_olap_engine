
// A complete script is a list of statements
pub type Script = Vec<Statement>;

#[derive(Debug, PartialEq, Clone)]
pub enum Statement {
    FunctionDecl(FunctionDecl),
    VariableDecl(VariableDecl),
    Assignment(Assignment),
    If(IfStmt),
    While(WhileStmt),
    CellView(CellViewStmt),
    Break,
    Continue,
    Return(Option<Expression>),
    Import(ImportStmt),
    Expr(Expression),
}

#[derive(Debug, PartialEq, Clone)]
pub struct FunctionDecl {
    pub return_type: Type,
    pub name: String,
    pub params: Vec<Parameter>,
    pub body: Vec<Statement>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Parameter {
    pub type_name: Type,
    pub name: String,
}

#[derive(Debug, PartialEq, Clone)]
pub struct VariableDecl {
    pub type_name: Type,
    pub name: String,
    pub value: Option<Expression>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Assignment {
    pub target: PathIdentifier, // Can be a simple identifier or a path
    pub value: Expression,
}

#[derive(Debug, PartialEq, Clone)]
pub struct IfStmt {
    pub condition: Expression,
    pub body: Vec<Statement>,
    pub else_if_clauses: Vec<ElseIfClause>,
    pub else_clause: Option<Vec<Statement>>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct ElseIfClause {
    pub condition: Expression,
    pub body: Vec<Statement>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct WhileStmt {
    pub condition: Expression,
    pub body: Vec<Statement>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct CellViewStmt {
    pub arguments: Vec<Expression>,
    pub body: Vec<Statement>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct ImportStmt {
    pub path: String,
    pub alias: String,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Expression {
    Literal(Literal),
    Identifier(String),
    PathIdentifier(PathIdentifier),
    ArrayLiteral(Vec<Expression>),
    FunctionCall(FunctionCall),
    ArrayAccess(ArrayAccess),
    DimMemberMapping(DimMemberMapping),
    UnaryOperation(UnaryOp, Box<Expression>),
    BinaryOperation(Box<Expression>, BinaryOp, Box<Expression>),
}

#[derive(Debug, PartialEq, Clone)]
pub enum Literal {
    Number(f64),
    String(String),
}

#[derive(Debug, PartialEq, Clone)]
pub struct PathIdentifier {
    pub parts: Vec<String>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: Vec<Expression>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct ArrayAccess {
    pub array: String,
    pub index: Box<Expression>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct DimMemberMapping {
    pub dimension: String,
    pub member: Box<Expression>, // Can be a string literal, an array literal, or an identifier
}


#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Type {
    String,
    Number,
    Void,
    Var,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum UnaryOp {
    Not,
    Negate,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum BinaryOp {
    // Arithmetic
    Add,
    Subtract,
    Multiply,
    Divide,
    IntegerDivide,
    Power,
    // String
    Concat,
    // Logical
    Or,
    And,
    // Comparison
    Eq,
    Neq,
    Lt,
    Gt,
    Lte,
    Gte,
    TextEq,
    TextNeq,
    TextLt,
    TextGt,
    TextLte,
    TextGte,
}
