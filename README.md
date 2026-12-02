# mylang

![Language](https://img.shields.io/badge/written%20in-Rust-orange?logo=rust&logoColor=white)
![Status](https://img.shields.io/badge/status-in%20development-blue)

**A small, Rust-inspired compiled programming language built from scratch in Rust.**

## Why I started this project

I started this project to understand what actually happens between writing a line of code and running a native executable. Instead of just learning how to use programming languages, I want to learn how to build one.

My goal is to explore compiler design while improving my understanding of Rust, ownership, memory management, recursion, algorithms and data structures. This is primarily an educational project, not an attempt to replace Rust or C++.

## Language syntax

The language currently uses a minimal Rust-inspired syntax:

```rust
fn add ( a , b ) {
    return a + b ;
}

fn main ( ) {
    let x = 10 ;
    let y = 20 ;
    let result = add ( x , y ) ;

    result = result * 2 ;
    print ( result ) ;
}
```

This example illustrates syntax supported by the parser, not a program that can be compiled and executed yet. Function names, variables and calls are not semantically checked at this stage.

For now, whitespace between tokens is mandatory. This is an intentional simplification of the lexer so I can focus on the other parts of the compiler.

## Compiler architecture

```mermaid
flowchart TD
    A[Source code] --> B[Lexer]
    B --> C[Parser]
    C --> D[Abstract Syntax Tree]
    D --> E[Semantic analysis]
    E --> F[Rust code generation]
    F --> G[rustc]
    G --> H[Native executable]
```

The initial backend will translate mylang into Rust source code and use `rustc` to produce native executables. In the future, I may explore direct assembly generation or another lower-level backend.

## Current progress

- [x] Lexer and token classification
- [x] Syntax validation
- [x] Variable declarations and assignments
- [x] Arithmetic expressions and parentheses
- [x] Function declarations, parameters and calls
- [x] Return statements
- [ ] Abstract syntax tree (AST)
- [ ] Operator precedence and associativity in the AST
- [ ] Semantic analysis and variable scopes
- [ ] Static type system
- [ ] Rust code generation
- [ ] Native executable generation
- [ ] Conditions and loops
- [ ] Standard library and compiler optimizations

Completed language features currently refer to syntax recognition only, not runtime behaviour.

## Project structure

```text
mylang/
├── Cargo.toml
└── src/
    ├── main.rs      # Entry point and development tests
    ├── lexer.rs     # Converts source code into tokens
    └── parser.rs    # Validates token structure
```

## Getting started

You need Rust and Cargo installed. From the project directory, run:

```bash
cargo run
```

To check whether the Rust project compiles:

```bash
cargo check
```

The project currently demonstrates tokenization and syntax validation. A command-line interface for compiling mylang source files is planned.

## Design philosophy

- **KISS — Keep It Simple, Stupid.** Prefer simple, understandable implementations.
- **DRY — Don't Repeat Yourself.** Reuse shared compiler logic where appropriate.
- **YAGNI — You Aren't Gonna Need It.** Implement features when they become necessary, rather than designing everything in advance.
- **Learn by building.** Write the core compiler components myself and understand the decisions behind them.

## First major milestone

Compile a complete program written in mylang into a working native executable.

The goal is not just to make a language that works, but to understand why it works.
