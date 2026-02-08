mod lexer;
mod rc;

use std::{
    fs::File,
    io::{self, BufRead, BufReader},
    path::Path,
};

use lexopt::prelude::*;

fn execute_lines<R: BufRead>(ctx: &mut rc::ExecutionContext, reader: R) -> io::Result<()> {
    for line in reader.lines() {
        let line = line?;
        ctx.execute(line.as_str());
        if ctx.level < 0 {
            break;
        }
    }
    Ok(())
}

fn execute_path(ctx: &mut rc::ExecutionContext, path: &Path) {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(reason) => panic!("couldn't open {}: {}", path.display(), reason),
    };
    _ = execute_lines(ctx, BufReader::new(file));
}

fn display_help(progname: &str) {
    let v = env!("CARGO_PKG_VERSION");
    println!("rc v{v}");
    println!("USAGE: {progname} [OPTIONS] ([FILE]...)");

    println!("OPTIONS:");
    println!("  -e, --expression [EXPRESSION] - evaluate expression");
    println!("  -f, --file [FILE]             - evaluate content of the file");
    println!("      --max-recursion [VALUE]   - set max. recursion level");
    println!("  -h, --help                    - display this message");
    println!("  -V, --version                 - display version information");
    println!("  -i, --interactive             - force interactive mode");
}

fn display_version() {
    let v = env!("CARGO_PKG_VERSION");
    println!("v{v}");
}

fn main() -> Result<(), lexopt::Error> {
    let mut ctx = rc::ExecutionContext::new(4);
    ctx.register_defaults();

    let mut do_interactive = true;

    let mut argparser = lexopt::Parser::from_env();
    while let Some(arg) = argparser.next()? {
        match arg {
            Short('e') | Long("expression") => {
                do_interactive = false;
                let s: String = argparser.value()?.parse()?;
                ctx.execute(s.as_str());
            }
            Short('f') | Long("file") => {
                do_interactive = false;
                let path = argparser.value()?;
                let path = Path::new(&path);
                execute_path(&mut ctx, path);
            }
            Long("max-recursion") => {
                ctx.max_level = argparser.value()?.parse()?;
            }
            Short('h') | Long("help") => {
                display_help(argparser.bin_name().unwrap_or("rc"));
                return Ok(());
            }
            Short('V') | Long("Version") => {
                display_version();
                return Ok(());
            }
            Short('i') | Long("interactive") => {
                do_interactive = true;
            }
            Value(v) => {
                do_interactive = false;
                execute_path(&mut ctx, Path::new(&v));
            }
            _ => return Err(arg.unexpected()),
        }
    }

    if do_interactive {
        let stdin = io::stdin();
        _ = execute_lines(&mut ctx, stdin.lock());
    }

    Ok(())
}
