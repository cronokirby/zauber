use std::{iter::Peekable, str::CharIndices};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Token<'a> {
    Ident(&'a str),
    Num(u64),
    Do,
    Colon,
    Equals,
    SemiColon,
    RBrace,
    LBrace,
}

struct Lexer<'a> {
    code: &'a str,
    iter: Peekable<CharIndices<'a>>,
}

impl<'a> Lexer<'a> {
    fn new(code: &'a str) -> Self {
        Self {
            code,
            iter: code.char_indices().peekable(),
        }
    }

    fn ident(&mut self, i: usize) -> &'a str {
        let start = i;
        let mut end = start;
        while let Some((j, x)) = self.iter.peek() {
            if !x.is_alphanumeric() {
                end = *j;
                break;
            }
            self.iter.next();
        }
        &self.code[start..end]
    }

    fn num(&mut self, i: usize) -> Token<'a> {
        let start = i;
        let mut end = start;
        while let Some((j, x)) = self.iter.peek() {
            if !x.is_ascii_digit() {
                end = *j;
                break;
            }
            self.iter.next();
        }
        let num: u64 = self.code[start..end]
            .parse()
            .expect("failed to parse number");
        Token::Num(num)
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        use Token::*;

        loop {
            match self.iter.peek().cloned() {
                Some((_, ':')) => {
                    self.iter.next();
                    break Some(Colon);
                }
                Some((_, '=')) => {
                    self.iter.next();
                    break Some(Equals);
                }
                Some((_, ';')) => {
                    self.iter.next();
                    break Some(SemiColon);
                }
                Some((_, '}')) => {
                    self.iter.next();
                    break Some(RBrace);
                }
                Some((_, '{')) => {
                    self.iter.next();
                    break Some(LBrace);
                }
                Some((i, a)) if a.is_alphabetic() => {
                    self.iter.next();
                    let out = match self.ident(i) {
                        "do" => Do,
                        other => Ident(other),
                    };
                    break Some(out);
                }
                Some((i, a)) if a.is_ascii_digit() => {
                    self.iter.next();
                    break Some(self.num(i));
                }
                Some((_, w)) if w.is_whitespace() => {
                    self.iter.next();
                }
                Some((i, t)) => {
                    panic!("unexpected token {t:?} at position {i}");
                }
                None => break None,
            }
        }
    }
}

/// Run the lexer on some source code, producing an iterator of tokens.
pub fn lex<'a>(code: &'a str) -> impl Iterator<Item = Token<'a>> {
    Lexer::new(code)
}
