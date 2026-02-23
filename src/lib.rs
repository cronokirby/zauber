mod interpret;
mod lex;
mod parse;

/// Interpret a program, returning the result.
pub fn interpret(input: &str) -> u64 {
    let tokens = lex::lex(input).collect::<Vec<_>>();
    let ast = parse::parse(&tokens);
    interpret::interpret(ast)
}
