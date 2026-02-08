use crate::lexer::{Lexer, Token};
use bigdecimal::{BigDecimal, ToPrimitive};
use std::{
    collections::HashMap,
    io::{self, BufRead, Write},
};

#[derive(Debug, Clone)]
pub enum Cell {
    Number(BigDecimal),
    String(String),
}

pub type Stack = Vec<Cell>;

// Context of single expression
// Used, when callback has to do some parsing (ex. when fetching register name, etc.)
pub struct ExpressionContext {
    pub lexer: Lexer,
}

// Context of interpreter
pub struct ExecutionContext {
    pub dstack: Stack,
    dispatch_table: HashMap<char, DispatchFn>,
    pub registers: HashMap<char, Stack>,
    pub level: i32,
    pub max_level: i32,
    pub prec: usize,
}

pub type DispatchFn = fn(&mut ExecutionContext, &mut ExpressionContext);

impl ExecutionContext {
    pub fn new(prec: usize) -> Self {
        Self {
            dstack: Stack::new(),
            dispatch_table: HashMap::new(),
            registers: HashMap::new(),
            level: 0,
            prec,
            max_level: i32::MAX,
        }
    }

    pub fn execute(&mut self, src: &str) {
        let level = self.level;
        if level == self.max_level {
            println!("dc: exceeded max recursion depth");
            return;
        }

        self.level += 1;

        let mut ectx = ExpressionContext::new(src);

        while let Some(t) = ectx.lexer.next_token() {
            match t {
                Token::Command(c) => self.dispatch(c, &mut ectx),
                Token::Number(n) => self.dstack.push(Cell::Number(n)),
                Token::String(s) => self.dstack.push(Cell::String(s)),
            }

            if self.level <= level {
                break;
            }
        }

        self.level -= 1;
    }

    fn dispatch(&mut self, cmd: char, expr_ctx: &mut ExpressionContext) {
        match self.dispatch_table.get(&cmd) {
            Some(f) => f(self, expr_ctx),
            None => println!("dc: command `{cmd}` not implemented"),
        }
    }

    pub fn register_command(&mut self, cmd: char, f: DispatchFn) {
        self.dispatch_table.insert(cmd, f);
    }

    fn display_cell(&self, c: &Cell) {
        match c {
            Cell::String(s) => print!("{s}"),
            Cell::Number(v) => {
                let prec = self.prec;
                print!("{v:.prec$}")
            }
        }
    }

    pub fn register_defaults(&mut self) {
        self.register_command('+', command_add);
        self.register_command('-', command_sub);
        self.register_command('*', command_mul);
        self.register_command('/', command_div);
        self.register_command('%', command_rem);
        self.register_command('^', command_pow);
        self.register_command('v', command_sqrt);

        self.register_command('p', command_print);
        self.register_command('P', command_print_p);
        self.register_command('f', command_stackdump);
        self.register_command('q', command_quit);
        self.register_command('Q', command_quit_pop);
        self.register_command('d', command_dup);
        self.register_command('c', command_clear);
        self.register_command('k', command_prec);
        self.register_command('K', command_push_prec);

        self.register_command('s', command_regstore);
        self.register_command('S', command_regstore_push);
        self.register_command('l', command_regload);
        self.register_command('L', command_regload_pop);

        self.register_command('x', command_exec);
        self.register_command('>', command_exec_gt);
        self.register_command('<', command_exec_lt);
        self.register_command('?', command_readline);

        self.register_command('猫', command_猫);
    }
}

impl ExpressionContext {
    fn new(src: &str) -> Self {
        return Self {
            lexer: Lexer::new(src),
        };
    }
}

fn command_add(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if exec.dstack.len() < 2 {
        println!("dc: not enough elements on the stack");
        return;
    }

    let a = exec.dstack.pop().unwrap();
    let b = exec.dstack.pop().unwrap();

    match (a, b) {
        (Cell::Number(a), Cell::Number(b)) => {
            exec.dstack.push(Cell::Number(a + b));
        }
        (Cell::String(a), Cell::String(b)) => {
            let mut s = String::with_capacity(a.len() + b.len());
            s.push_str(&b);
            s.push_str(&a);
            exec.dstack.push(Cell::String(s));
        }
        _ => println!("dc/add: can't add string to a number"),
    }
}

fn command_sub(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if exec.dstack.len() < 2 {
        println!("dc: not enough elements on the stack");
        return;
    }

    let a = exec.dstack.pop().unwrap();
    let b = exec.dstack.pop().unwrap();

    match (a, b) {
        (Cell::Number(a), Cell::Number(b)) => {
            exec.dstack.push(Cell::Number(b - a));
        }
        _ => println!("dc/sub: can't subtract a string"),
    }
}

fn command_div(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if exec.dstack.len() < 2 {
        println!("dc: not enough elements on the stack");
        return;
    }

    let a = exec.dstack.pop().unwrap();
    let b = exec.dstack.pop().unwrap();

    match (a, b) {
        (Cell::Number(a), Cell::Number(b)) => {
            exec.dstack.push(Cell::Number(b / a));
        }
        _ => println!("dc/div: can't divide with string"),
    }
}

fn command_rem(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if exec.dstack.len() < 2 {
        println!("dc: not enough elements on the stack");
        return;
    }

    let a = exec.dstack.pop().unwrap();
    let b = exec.dstack.pop().unwrap();

    match (a, b) {
        (Cell::Number(a), Cell::Number(b)) => {
            exec.dstack.push(Cell::Number(b % a));
        }
        _ => println!("dc/rem: can't divide with string"),
    }
}

fn command_mul(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if exec.dstack.len() < 2 {
        println!("dc: not enough elements on the stack");
        return;
    }

    let a = exec.dstack.pop().unwrap();
    let b = exec.dstack.pop().unwrap();

    match (a, b) {
        (Cell::Number(a), Cell::Number(b)) => {
            exec.dstack.push(Cell::Number(a * b));
        }
        _ => println!("dc/mul: can't multiply a string"),
    }
}

fn command_pow(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if exec.dstack.len() < 2 {
        println!("dc: not enough elements on the stack");
        return;
    }

    let a = exec.dstack.pop().unwrap();
    let b = exec.dstack.pop().unwrap();

    match (a, b) {
        (Cell::Number(a), Cell::Number(b)) => {
            // Round and convert BigDecimal to i64
            match a.round(0).to_i64() {
                Some(exponent) => {
                    exec.dstack.push(Cell::Number(b.powi(exponent)));
                }
                None => {
                    println!("dc/pow: exponent too large or invalid");
                    // Push values back if you want to preserve them
                    exec.dstack.push(Cell::Number(b));
                    exec.dstack.push(Cell::Number(a));
                }
            }
        }
        _ => println!("dc/mul: can't multiply a string"),
    }
}

fn command_sqrt(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if exec.dstack.is_empty() {
        println!("dc: stack is empty");
        return;
    }

    let a = exec.dstack.last().unwrap();

    match a {
        Cell::Number(a) => match a.sqrt() {
            Some(ar) => exec.dstack.push(Cell::Number(ar)),
            None => println!("dc/sqrt: math error"),
        },
        _ => println!("dc/mul: can't multiply a string"),
    }
}

fn command_prec(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if exec.dstack.is_empty() {
        println!("dc: stack is empty");
        return;
    }

    let a = exec.dstack.pop().unwrap();

    match a {
        Cell::Number(v) => exec.prec = v.to_usize().unwrap_or(4),
        _ => println!("dc/prec: exected a number"),
    }
}

fn command_print(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if exec.dstack.is_empty() {
        println!("dc: stack is empty");
        return;
    }

    let a = exec.dstack.last().unwrap();

    exec.display_cell(&a);
    io::stdout()
        .lock()
        .write(b"\n")
        .expect("Failed to print to stdout");
}

fn command_print_p(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if exec.dstack.is_empty() {
        println!("dc: stack is empty");
        return;
    }

    let a = exec.dstack.pop().unwrap();

    exec.display_cell(&a);
    io::stdout()
        .lock()
        .flush()
        .expect("Failed to print to stdout");
}

fn command_quit(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if exec.level > 0 {
        exec.level -= 1;
    }
}

fn command_quit_pop(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if let Some(cell) = exec.dstack.pop() {
        match cell {
            Cell::Number(n) => {
                let n: i32 = n.to_i32().unwrap_or(0);
                exec.level -= n;
                if exec.level < 0 {
                    exec.level = 0;
                }
            }
            _ => println!("dc: expected number"),
        }
    } else {
        println!("dc: stack is empty");
    }
}

fn command_exec(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if exec.dstack.is_empty() {
        println!("dc: stack is empty");
        return;
    }

    match exec.dstack.pop().unwrap() {
        Cell::Number(n) => exec.dstack.push(Cell::Number(n)),
        Cell::String(s) => exec.execute(s.as_str()),
    }
}

fn command_dup(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    if exec.dstack.is_empty() {
        println!("dc: stack is empty");
        return;
    }

    exec.dstack.push(exec.dstack.last().unwrap().clone());
}

fn command_regstore(exec: &mut ExecutionContext, expr: &mut ExpressionContext) {
    if exec.dstack.is_empty() {
        println!("dc: stack is empty");
        return;
    }

    let c = exec.dstack.pop().unwrap();

    match expr.lexer.next_char() {
        Some(r) => {
            if !exec.registers.contains_key(&r) {
                exec.registers.insert(r, Stack::new());
            }
            let s = exec.registers.get_mut(&r).unwrap();
            if !s.is_empty() {
                _ = s.pop();
            }
            s.push(c);
        }
        None => println!("dc/regstore: expected register name"),
    }
}

fn command_regstore_push(exec: &mut ExecutionContext, expr: &mut ExpressionContext) {
    if exec.dstack.is_empty() {
        println!("dc: stack is empty");
        return;
    }

    let c = exec.dstack.pop().unwrap();

    match expr.lexer.next_char() {
        Some(r) => {
            if !exec.registers.contains_key(&r) {
                exec.registers.insert(r, Stack::new());
            }
            let s = exec.registers.get_mut(&r).unwrap();
            s.push(c);
        }
        None => println!("dc/regstore: expected register name"),
    }
}

fn command_regload(exec: &mut ExecutionContext, expr: &mut ExpressionContext) {
    match expr.lexer.next_char() {
        Some(r) => {
            if !exec.registers.contains_key(&r) {
                exec.registers.insert(r, Stack::new());
                return;
            }
            let s = exec.registers.get_mut(&r).unwrap();
            if s.is_empty() {
                exec.dstack.push(Cell::Number(0u32.into()));
                return;
            }
            exec.dstack.push(s.last().unwrap().clone());
        }
        None => println!("dc/regload: expected register name"),
    }
}

fn command_regload_pop(exec: &mut ExecutionContext, expr: &mut ExpressionContext) {
    match expr.lexer.next_char() {
        Some(r) => {
            if !exec.registers.contains_key(&r) {
                exec.registers.insert(r, Stack::new());
                return;
            }
            let s = exec.registers.get_mut(&r).unwrap();
            if s.is_empty() {
                exec.dstack.push(Cell::Number(0u32.into()));
                return;
            }

            if let Some(cell) = s.pop() {
                exec.dstack.push(cell);
            } else {
                println!("dc/regload: register stack is empty");
            }
        }
        None => println!("dc/regload: expected register name"),
    }
}

fn exec_reg(exec: &mut ExecutionContext, expr: &mut ExpressionContext) {
    let c: Cell;

    match expr.lexer.next_char() {
        Some(r) => {
            if !exec.registers.contains_key(&r) {
                exec.registers.insert(r, Stack::new());
                return;
            }
            let s = exec.registers.get_mut(&r).unwrap();
            if s.is_empty() {
                return;
            }
            c = s.last().unwrap().clone()
        }
        None => {
            println!("dc/regload: expected register name");
            return;
        }
    }

    match c {
        Cell::String(s) => exec.execute(s.as_str()),
        _ => println!("dc/regload: expected a string"),
    }
}

fn command_exec_gt(exec: &mut ExecutionContext, expr: &mut ExpressionContext) {
    if exec.dstack.len() < 2 {
        println!("dc: not enough elements on the stack");
        return;
    }

    let a = exec.dstack.pop().unwrap();
    let b = exec.dstack.pop().unwrap();

    match (a, b) {
        (Cell::Number(a), Cell::Number(b)) => {
            if a > b {
                exec_reg(exec, expr);
            }
        }
        _ => println!("dc: can't compare with a string"),
    }
}

fn command_exec_lt(exec: &mut ExecutionContext, expr: &mut ExpressionContext) {
    if exec.dstack.len() < 2 {
        println!("dc: not enough elements on the stack");
        return;
    }

    let a = exec.dstack.pop().unwrap();
    let b = exec.dstack.pop().unwrap();

    match (a, b) {
        (Cell::Number(a), Cell::Number(b)) => {
            if a < b {
                exec_reg(exec, expr);
            }
        }
        _ => println!("dc: can't compare with a string"),
    }
}

fn command_readline(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    let stdin = std::io::stdin();
    let mut buf = String::new();
    match stdin.lock().read_line(&mut buf) {
        Err(_) => return,
        Ok(len) => {
            if len != 0 {
                exec.execute(buf.as_str());
            }
        }
    }
}

fn command_stackdump(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    let top = exec.dstack.len();
    println!("[{top}]");

    let v = &exec.dstack;

    for (i, cell) in v.iter().rev().enumerate() {
        print!("  {i}: ");
        exec.display_cell(cell);
        println!("");
    }
}

fn command_猫(_: &mut ExecutionContext, _: &mut ExpressionContext) {
    println!("o(=•ェ•=)m");
}

fn command_clear(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    exec.dstack.clear();
}

fn command_push_prec(exec: &mut ExecutionContext, _: &mut ExpressionContext) {
    exec.dstack.push(Cell::Number((exec.prec as u64).into()));
}
