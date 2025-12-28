mod dc;
mod lexer;

fn main() {
    // let src: String = "34 35 +p [Hatsune ] [Miku] +p 猫".to_string();
    let mut ctx = dc::ExecutionContext::new(4);
    ctx.register_defaults();

    ctx.execute("[d*]sś".to_string());
    println!("{:?}", ctx.registers.get(&'ś'));

    ctx.execute("5 lś".to_string());
    println!("{:?}", ctx.dstack);

    ctx.execute("xp".to_string());

    ctx.execute("[3^]st 2".to_string());
    ctx.execute("ltx p".to_string());
    ctx.execute("ltx p".to_string());
    ctx.execute("ltx p".to_string());
    ctx.execute("ltx p".to_string());
    ctx.execute("ltx p".to_string());

    ctx.execute("200k".to_string());
    ctx.execute("2vp".to_string());
}
