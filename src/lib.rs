use crate::lex::Token;
mod lex;

/// Interpret a program, returning the result.
pub fn interpret(input: &str) -> u64 {
    use Token::*;
    let mut tokens = lex::lex(input);
    assert_eq!(Some(Ident("main")), tokens.next());
    assert_eq!(Some(Colon), tokens.next());
    assert_eq!(Some(Ident("I32")), tokens.next());
    assert_eq!(Some(Ident("main")), tokens.next());
    assert_eq!(Some(Equals), tokens.next());
    let Some(Num(out)) = tokens.next() else {
        panic!("expected main = <NUMBER>");
    };
    out
}
