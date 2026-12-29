# Kiln

**A language for writing Readable, Reliable and Reasonable code.**

> *source in, solid out*

Kiln is a small, high-level programming language with a C-style feel, written in Rust. Source files (`.kiln`) are preprocessed, lexed, parsed into an AST, and run by a tree-walking interpreter.

**Status:** early alpha (`0.3.0`). The language is small and changing quickly.

## Example

```kiln
const LIMIT = 5;

func square(n: int) -> int {
    return n * n;
}

func main() -> void {
    considering (mut i = 1; i <= LIMIT; i = i + 1;) {
        print(i, "squared is", square(i));
    }
}
```

## Getting started

You need [Rust](https://www.rust-lang.org/tools/install) with Cargo.

```sh
git clone https://github.com/Azure-6-lgtm/Kiln-language.git
cd Kiln-language/Kiln
cargo build --release
```

Run a program:

```sh
cargo run -- hello.kiln
```

Or use the built binary:

```sh
Kiln hello.kiln
Kiln --ver
```

### Install and uninstall scripts

```sh
chmod +x install-kiln.sh uninstall-kiln.sh
./install-kiln.sh
./uninstall-kiln.sh
```

Files must end in `.kiln`, and execution starts at `func main()`.

## Language guide

### Comments

```kiln
// single line

/* multi
   line (does not nest) */
```

### Variables

`const` is immutable. `mut` can be reassigned.

```kiln
const name = "Kiln";
mut count = 0;
count = count + 1;
```

### Global variables

Declare them outside any function. They are set up in order, before `main` runs.

```kiln
mut count = 0;

func bump() -> void {
    count = count + 1;
}

func main() -> void {
    bump();
    bump();
    print(count); // 2
}
```

### Block scope

A variable declared inside a block disappears when the block ends. An inner variable can shadow an outer one.

```kiln
const x = 1;
when (True) {
    const x = 2;
    print(x); // 2
}
print(x); // 1
```

### Types

| Type | Notes |
|---|---|
| `int` | whole numbers |
| `float` | decimal numbers |
| `string` | double-quoted text |
| `bool` | `True` or `False` |
| `void` | no value |

Numbers are stored as 64-bit floats, so `2.0` counts as an `int`.

### Operators

| Kind | Operators |
|---|---|
| Arithmetic | `+` `-` `*` `/` and unary `-` |
| Comparison | `==` `!=` `<` `<=` `>` `>=` |
| Logic | `and` `or` `not` |
| Strings | `+` `==` `!=` |

### Conditionals

```kiln
func grade(score: int) -> string {
    when (score >= 90) {
        return "A";
    } otherwise when (score >= 80) {
        return "B";
    } otherwise {
        return "C";
    }
}
```

### Loops

```kiln
mut i = 3;
while (i > 0) {
    print(i);
    i = i - 1;
}

considering (mut j = 0; j < 3; j = j + 1;) {
    print(j);
}
```

In `considering`, the step currently needs its own `;` before `)`.

### Functions

Parameters are typed and immutable. The return type is optional.

```kiln
func factorial(n: int) -> int {
    when (n <= 1) {
        return 1;
    }
    return n * factorial(n - 1);
}
```

A declared return type is checked when the function returns.

### Including files

```kiln
@include test.kiln

func main() -> void {
    test();
}
```

`@include` pastes the file's text in place. Write it at the start of a line, with no semicolon. Paths are relative to the folder you run Kiln from.

### Built-ins

| Built-in | Result |
|---|---|
| `print(a, b, ...)` | prints values separated by spaces |
| `@functions()` | names of your functions |
| `@varType(x)` | type name as a string |
| `@isInt(x)` `@isFloat(x)` | `True` or `False` |
| `@isBool(x)` `@isString(x)` | `True` or `False` |
| `@toInt(x)` | whole number (decimals are cut off) |
| `@toBool(x)` | boolean |
| `@toString(x)` | string |

### Reserved words

Reserved for future features: `import` `struct` `enum` `switch` `case` `in` `try`

## Errors

Errors stop the program with a message and a code. Lexer and parser errors include a line and column; runtime errors do not yet. With `@include`, line numbers refer to the combined source.

| Code | Stage | Meaning |
|---|---|---|
| E001 | Parser | Expected one token, found another |
| E002 | Parser | A `void` function cannot return a value |
| E003 | Parser | Unexpected item at the top level |
| E004 | Parser | Expected a variable name |
| E005 | Parser | Expected a function name |
| E006 | Parser | Expected a parameter name |
| E007 | Parser | Expected a parameter type |
| E008 | Parser | Expected a return type |
| E009 | Parser | Unexpected token in an expression |
| E010 | Lexer | Multi-line comment not closed |
| E011 | Runtime | Undefined function |
| E012 | Runtime | Wrong number of arguments |
| E013 | Runtime | Wrong return type |
| E014 | Runtime | Invalid number |
| E015 | Runtime | Undefined variable |
| E016 | Runtime | Division by zero |
| E017 | Runtime | Invalid operand types |
| E018 | Runtime | Only named functions can be called |
| E019 | Runtime | `when` condition is not a `bool` |
| E020 | Runtime | Cannot assign to an immutable variable |
| E021 | Runtime | Cannot assign to an undefined variable |
| E022 | Lexer | Unterminated string |
| E023 | Lexer | Unexpected character |
| E024 | Runtime | `not` requires a `bool` |
| E025 | Runtime | `and` requires booleans |
| E026 | Runtime | `or` requires booleans |
| E027 | Runtime | `while` condition is not a `bool` |
| E028 | Parser | `considering` needs a variable declaration |
| E029 | Parser | `considering` needs an assignment step |
| E030 | Runtime | `considering` condition is not a `bool` |
| E031 | Runtime | Wrong number of arguments to a built-in |
| E032 | Runtime | Built-in cannot convert the value |

## Current limitations

- No `for` or `do while` loops, `break` or `continue`.
- No `%` or compound assignment such as `+=`.
- No arrays, structs or enums.
- Parameter types are not checked when a function is called.
- Booleans cannot be compared with `==` or `!=`.
- Strings have no escape sequences such as `\n`.
- Duplicate function names are not reported; the last one wins.

## Project layout

```
Kiln/
└── src/
    ├── main.rs          command-line entry point
    ├── preprocessor.rs  handles @include
    ├── token.rs         token definitions
    ├── lexer.rs         source text -> tokens
    ├── parser.rs        tokens -> AST
    ├── ast.rs           AST node definitions
    └── interpreter.rs   runs the AST
```

## Contributing

Issues and pull requests are welcome. See [Contributing](contributing.md).

## License

Kiln is licensed under the Mozilla Public License 2.0.

