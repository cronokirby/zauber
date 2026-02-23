use std::collections::HashMap;

use crate::parse::{Ast, Expr};

struct Context<'s> {
    scopes: Vec<HashMap<&'s str, u64>>,
}

impl<'s> Context<'s> {
    pub fn new() -> Self {
        Self { scopes: Vec::new() }
    }

    pub fn get(&self, name: &'s str) -> Option<u64> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).copied())
    }

    pub fn put(&mut self, name: &'s str, value: u64) {
        self.scopes.last_mut().unwrap().insert(name, value);
    }

    pub fn enter(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn exit(&mut self) {
        self.scopes.pop();
    }
}

/// Walk an AST, interpreting it, to produce a value.
///
/// This is very efficient, but great for testing.
pub fn interpret<'s>(ast: Ast<'s>) -> u64 {
    let mut ctx = Context::new();
    eval(&mut ctx, ast.main_expr)
}

fn eval<'s>(ctx: &mut Context<'s>, expr: Expr<'s>) -> u64 {
    use Expr::*;
    match expr {
        Num(x) => x,
        Name(n) => ctx.get(n).unwrap_or_else(|| panic!("undefined name: {n}")),
        Do(do_expr) => {
            ctx.enter();
            for assignment in do_expr.assignments {
                let value = eval(ctx, assignment.value);
                ctx.put(assignment.name, value);
            }
            let out = eval(ctx, *do_expr.value);
            ctx.exit();
            out
        }
    }
}
