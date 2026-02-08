# rc - dc oxidized

`dc` unix utility rewritten in rust.

This implementation follows the basic dc implementation, without gnu extensions.

## usage

If you're not familiar with `dc` - it's a stack-based, arbitrary precission, RPN calculator with registers, strings and macros. You can type numbers or strings to push them onto stack, and input single-character commands to do operations on stack or registers. Strings are delimited using `[` and `]` characters (different to the usual quotes), and don't support any escaping - meaning you can't define macros in macros.

You can build and run the project with cargo:

```bash
cargo build
cargo run
```

### BNF-like syntax description

```bnf
<expression> ::= (<command> | <string> | <number>)*
<command>    ::= <codepoint> | <codepoint> <register>
<string>     ::= "[" <codepoint>* "]"
<number>     ::= <floating-point-literal>
<register>   ::= <codepoint>
```

The CLI interface is the same, as in regular `dc`. You can read available flags and options by running the executable with `-h` or `--help`.

### Example

```bash
$ ./target/debug/rc -e "2dddd" -e "^^^^" -i
p
2003529930406846464979072351560255750447825475569751419265016973710894059556311453089506130880933348e+19629
q
```

## builtin commands

| command | stack (pre -- post) | short description                                              |
| ------- | ------------------- | -------------------------------------------------------------- |
| `+`     | `a b -- b+a`        | adds two numbers or concatenates two strings                   |
| `-`     | `a b -- b-a`        | subtracts two numbers                                          |
| `*`     | `a b -- b*a`        | multiplies two numbers                                         |
| `/`     | `a b -- b/a`        | divides two numbers                                            |
| `%`     | `a b -- b%a`        | calculates reminder of division                                |
| `^`     | `a b -- b^a`        | exponentiates `b` to the power of `a`                          |
| `v`     | `a -- sqrt(a)`      | calculates square root of number                               |
| `p`     | `a -- a`            | prints top-most stack cell with newline                        |
| `P`     | `a -- `             | prints top-most stack cell without newline and pops it         |
| `f`     | ` -- `              | prints out current data stack state                            |
| `q`     | ` -- `              | if in macro: quits macro; otherwise: quits evaluation          |
| `Q`     | `N -- `             | quits `N` levels of recursion                                  |
| `d`     | `a -- a a`          | duplicates top-most cell from the stack                        |
| `c`     | `... -- `           | clears stack                                                   |
| `k`     | `N -- `             | sets output precission to `N`                                  |
| `K`     | ` -- N`             | pushes current output precission onto stack                    |
| `sX`    | `a -- `             | stores top-most stack cell in register `X`                     |
| `SX`    | `a -- `             | pushes top-most stack cell onto register `X` stack             |
| `lX`    | ` -- a`             | loads value from top of register `X` and puts it on the stack  |
| `LX`    | ` -- a`             | pops value from register `X` and puts it on the stack          |
| `x`     | `m -- `             | evaluates string from the top of stack as expression           |
| `>X`    | `a b -- `           | `if b > a` loads string from register `X` and evaluates it     |
| `<X`    | `a b -- `           | `if b < a` loads string from register `X` and evaluates it     |
| `?`     | ` -- `              | reads line from standard input and evaluates it                |

You can define new commands, and assign them to any unicode codepoint, using `register_command` method of `ExecutionContext` struct, found [in this module](src/rc.rs).

### register syntax & behavior

There are some commands (`s`, `S`, `l`, `L`, `>` and `<`), that require a register codepoint (Any single UTF8 character) to be provided right after command character (no whitespace or other commands may be present).

The there are as many registers, as you can name using a single unicode codepoint. `ą`, `猫`, `🐱`, etc. are all valid register names.

Every register can act as a regular, single-value register, or as a separate stack. When loading from an empty register, `0` will be pushed onto data stack. When poping (`L` command) from an empty register, error will be displayed, and no value will be pushed onto data stack. When storing (`s` command) into register, that has previously been used as stack, the top-most element will be replaced with stored value, and the rest of the stack will not be lost.

## codebase description

```
.
|-- examples             # examples of programs written in dc
|   |-- circle_area.dc
|   `-- factorial.dc
`-- src                  
    |-- lexer.rs         # everything to do with tokenizing expressions
    |-- main.rs          # does cli parsing and file IO, invokes interpreter
    `-- rc.rs            # interpreter itself - does the actual work
```

## license

see [LICENSE](LICENSE)
