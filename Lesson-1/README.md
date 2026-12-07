# Rust Learning Journey --- Day 1: Fundamentals

> **Goal:** Build a solid foundation in Rust by understanding what Rust
> is, how Rust programs are compiled, how Cargo organizes projects, and
> how to use variables, data types, functions, and control flow.
>
> **Environment:** Windows 11 · PowerShell · Rust stable · MSVC
> toolchain · Visual Studio Code / Visual Studio Build Tools

---

## Learning objectives

By the end of Day 1, you should be able to:

- Explain what Rust is and where it is useful.
- Describe the basic Rust compilation pipeline.
- Distinguish `rustc`, Cargo, the linker, and Rust toolchains.
- Create, build, run, format, and check a Cargo project.
- Declare immutable and mutable variables.
- Explain constants and variable shadowing.
- Use Rust's scalar and compound data types.
- Write functions with typed parameters and return values.
- Use `if`, `loop`, `while`, and `for`.
- Complete the exercises and mini-project at the end of this guide.

## 1. What is Rust?

Rust is a systems programming language focused on performance, memory
safety, and concurrency. It is commonly used where developers need
efficient native code and strong compile-time checks.

### 1.1 Why Rust?

**Performance** - Rust compiles to native machine code. - It is designed
to provide performance suitable for systems and infrastructure
software. - It offers abstractions intended to avoid unnecessary runtime
overhead.

**Memory safety** - Rust checks ownership and borrowing rules at compile
time. - These rules prevent many common memory errors, such as dangling
references and use-after-free. - Ordinary Rust memory management does
not require a tracing garbage collector.

**Concurrency** - Rust's type system helps prevent certain data races at
compile time. - It provides tools for writing concurrent and
asynchronous applications.

**Productivity** - Cargo provides project creation, dependency
management, building, testing, formatting, and documentation commands. -
The compiler diagnostics and ecosystem tools help identify issues early.

### 1.2 Where is Rust used?

Examples of areas where Rust can be useful:

---

Area Example use

---

Systems programming Low-level utilities and system
components

Backend services Efficient APIs and network services

Cloud infrastructure Proxies, networking, and
infrastructure tools

Developer tooling Command-line applications and build
tools

WebAssembly Compiled modules that run in
supported WebAssembly environments

Data and AI infrastructure Performance-sensitive processing
components

---

Rust is not a replacement for every language. It can complement a stack
that already uses TypeScript, Python, C++, or other languages.

### 1.3 A useful comparison

---

Language Common execution model Memory management
overview

---

JavaScript Commonly Garbage-collected
interpreted/JIT-compiled  
 by an engine such as V8

Python (CPython) Source is compiled to Reference counting plus
bytecode and executed by cyclic garbage
the interpreter collection

C++ Commonly compiled ahead of Programmer-controlled
time to native code resource management,
RAII, and smart
pointers

Rust Commonly compiled ahead of Ownership and
time to native code borrowing, checked at
compile time

---

These are broad descriptions; implementations and runtime details vary.

---

## 2. How a Rust program is compiled

Create a file named `main.rs`:

```rust
fn main() {
    println!("Hello, world!");
}
```

A typical native Rust build involves these stages:

1.  **Source code:** You write Rust code in `.rs` files.
2.  **Parsing and analysis:** The compiler parses the program and
    performs name, type, and other semantic checks.
3.  **Borrow checking:** The compiler checks ownership and borrowing
    rules.
4.  **Code generation:** Rust's compiler generates lower-level code and
    uses LLVM for native code generation on common targets.
5.  **Linking:** The platform linker combines object files and required
    libraries into an executable.
6.  **Execution:** The operating system loads and runs the executable.

### 2.1 The tools involved

- **`rustc`:** The Rust compiler. It compiles Rust source code.
- **Cargo:** Rust's build system and package manager. It invokes the
  compiler and coordinates project builds and dependencies.
- **Linker:** A platform tool that links compiled object files and
  libraries. On the Windows MSVC target, this is commonly Microsoft's
  `link.exe`.
- **`rustup`:** The Rust toolchain installer and manager. It installs
  and updates Rust toolchains and components.

### 2.2 Compile a single file with `rustc`

In PowerShell:

```powershell
mkdir C:\Programming\RUST\day-1-rustc
cd C:\Programming\RUST\day-1-rustc
notepad main.rs
```

Paste:

```rust
fn main() {
    println!("Compiled directly with rustc!");
}
```

Save the file, then run:

```powershell
rustc .\main.rs
.\main.exe
```

This is useful for understanding the compiler directly. For normal
multi-file projects, use Cargo.

### 2.3 The MSVC linker on Windows

For the `x86_64-pc-windows-msvc` target, Rust needs the Microsoft C/C++
build tools and Windows SDK. If you see an error saying `link.exe`
cannot be found, check that the Visual Studio Build Tools installation
includes the **Desktop development with C++** workload and the MSVC
x64/x86 tools.

A Developer PowerShell for Visual Studio can initialize the compiler
environment. You can check the linker with:

```powershell
where.exe link.exe
```

Visual Studio Code is an editor; it does not itself provide the MSVC
linker.

---

## 3. Rust toolchain and Cargo

### 3.1 Check the installed tools

Run these commands in PowerShell:

```powershell
rustup --version
rustc --version
cargo --version
rustup show
rustup target list --installed
```

- `rustup --version` shows the toolchain manager version.
- `rustc --version` shows the compiler version.
- `cargo --version` shows the Cargo version.
- `rustup show` displays the active toolchain and installed
  toolchains.
- `rustup target list --installed` displays installed compilation
  targets.

### 3.2 Select and update the stable MSVC toolchain

```powershell
rustup default stable-x86_64-pc-windows-msvc
rustup update stable
```

The MSVC target is appropriate for a standard native Windows setup using
Visual Studio Build Tools.

### 3.3 Create a Cargo project

```powershell
cd C:\Programming\RUST
cargo new hello-rust
cd hello-rust
code .
```

If the `code` command is not available, open VS Code and use **File →
Open Folder** to open the project directory.

### 3.4 Understand the project structure

```text
hello-rust/
├── Cargo.toml
├── Cargo.lock
├── src/
│   └── main.rs
└── target/
    └── debug/
        └── hello-rust.exe
```

---

Item Purpose

---

`Cargo.toml` Package metadata, edition, and
dependency declarations

`Cargo.lock` Records the resolved dependency
versions for reproducible
application builds

`src/` Main source-code directory

`src/main.rs` Binary application's entry point

`target/` Generated build artifacts; normally
not committed to Git

---

`Cargo.lock` may not appear until Cargo resolves dependencies or builds
the project.

### 3.5 Understand `Cargo.toml`

A new project may contain:

```toml
[package]
name = "hello-rust"
version = "0.1.0"
edition = "2024"

[dependencies]
```

- `name`: Package name.
- `version`: Package version.
- `edition`: Rust language edition used by the package.
- `[dependencies]`: External crates used by the project.

For example, a project can declare Serde like this:

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
```

Cargo resolves and downloads dependencies when needed. Do not add
dependencies unless the project uses them.

### 3.6 Essential Cargo commands

---

Command Purpose

---

`cargo new app-name` Create a new package

`cargo init` Initialize a package in an existing
directory

`cargo check` Check the project without producing
the final executable

`cargo build` Compile the project in the
development profile

`cargo build --release` Compile an optimized release build

`cargo run` Build and run the binary

`cargo test` Compile and run tests

`cargo fmt` Format Rust code

`cargo clippy` Run Clippy lints

`cargo doc --open` Generate and open documentation

`cargo clean` Remove generated build artifacts

---

---

## 4. Variables and mutability

Rust variables are immutable by default. This means a binding cannot be
assigned a new value unless it is declared with `mut`.

### 4.1 Immutable variables

```rust
fn main() {
    let name = "Suraj";
    println!("Name: {name}");
}
```

Trying to reassign `name` causes a compile-time error:

```rust,compile_fail
fn main() {
    let age = 22;
    age = 23; // Error: cannot assign twice to an immutable variable
    println!("{age}");
}
```

### 4.2 Mutable variables

Use `mut` when reassignment is required:

```rust
fn main() {
    let mut age = 22;

    println!("Before: {age}");

    age = 23;

    println!("After: {age}");
}
```

Output:

```text
Before: 22
After: 23
```

### 4.3 Constants

Constants use `const`, require an explicit type, and must be initialized
with a constant expression.

```rust
const MAX_USERS: u32 = 1_000;

fn main() {
    println!("Maximum users: {MAX_USERS}");
}
```

A constant is not a mutable variable. It cannot be reassigned.

### 4.4 `let` versus `mut` versus `const`

Form Meaning

---

`let value = 10;` Immutable variable binding
`let mut value = 10;` Mutable variable binding
`const LIMIT: u32 = 10;` Constant item with an explicit type

### 4.5 Shadowing

Shadowing means declaring a new variable binding with the same name as
an earlier binding.

```rust
fn main() {
    let value = "100";
    let value: i32 = value.parse().expect("Please provide a valid integer");

    println!("Value: {value}");
}
```

The first `value` is a string slice. The second `value` is a new binding
of type `i32`.

Shadowing can also change a variable's type. This is different from
mutability: `mut` changes the value held by a mutable binding, while
shadowing creates a new binding.

---

## 5. Data types

Rust is statically typed. Every value has a type, and the compiler
checks type correctness. The compiler often infers a type from context,
but you can also write explicit annotations.

Rust's built-in types include scalar and compound types.

### 5.1 Integer types

Rust provides signed and unsigned integer types.

Type Width Description

---

`i8` 8-bit Signed integer
`i16` 16-bit Signed integer
`i32` 32-bit Signed integer
`i64` 64-bit Signed integer
`i128` 128-bit Signed integer
`isize` Pointer-sized Signed integer
`u8` 8-bit Unsigned integer
`u16` 16-bit Unsigned integer
`u32` 32-bit Unsigned integer
`u64` 64-bit Unsigned integer
`u128` 128-bit Unsigned integer
`usize` Pointer-sized Unsigned integer

For example, `i8` ranges from -128 to 127, while `u8` ranges from 0 to 255. On a 64-bit target, `usize` and `isize` are 64 bits.

```rust
fn main() {
    let age: u8 = 22;
    let salary: u32 = 50_000;
    let population: u64 = 1_000_000;

    println!("Age: {age}");
    println!("Salary: {salary}");
    println!("Population: {population}");
}
```

Underscores can make large numeric literals easier to read: `1_000_000`.

### 5.2 Floating-point types

Rust provides:

- `f32`: 32-bit floating-point number.
- `f64`: 64-bit floating-point number.

The default inferred floating-point type is `f64`.

```rust
fn main() {
    let price: f64 = 99.99;
    let temperature: f32 = 36.5;

    println!("Price: {price}");
    println!("Temperature: {temperature}");
}
```

Floating-point values are approximations for many decimal fractions. For
financial calculations, consider integer minor units (such as paise) or
a decimal arithmetic crate rather than assuming binary floating-point is
exact.

### 5.3 Boolean

The Boolean type is `bool`, with two possible values: `true` and
`false`.

```rust
fn main() {
    let is_student: bool = true;
    let is_employed: bool = false;

    println!("Student: {is_student}");
    println!("Employed: {is_employed}");
}
```

### 5.4 Character

Rust's `char` represents a Unicode scalar value and is written with
single quotes.

```rust
fn main() {
    let letter: char = 'S';
    let crab: char = '🦀';

    println!("{letter}");
    println!("{crab}");
}
```

A Rust `char` is four bytes in size. It is not the same as a UTF-8 byte
or a user-perceived grapheme (which can consist of multiple Unicode
scalar values).

### 5.5 Tuples

A tuple groups a fixed number of values, which can have different types.

```rust
fn main() {
    let user: (&str, u32, bool) = ("Suraj", 22, true);

    println!("Name: {}", user.0);
    println!("Age: {}", user.1);
    println!("Active: {}", user.2);
}
```

Tuple fields can be accessed using zero-based indexes such as `.0`,
`.1`, and `.2`.

You can also destructure a tuple:

```rust
fn main() {
    let (name, age, active) = ("Suraj", 22, true);

    println!("Name: {name}");
    println!("Age: {age}");
    println!("Active: {active}");
}
```

The unit type `()` is an empty tuple and is used when an expression has
no meaningful value to return.

### 5.6 Arrays

An array stores a fixed number of elements of the same type.

```rust
fn main() {
    let numbers: [i32; 5] = [10, 20, 30, 40, 50];

    println!("First element: {}", numbers[0]);
    println!("Array length: {}", numbers.len());
}
```

In `[i32; 5]`: - `i32` is the element type. - `5` is the array length.

Array indexes start at zero. An out-of-bounds index causes a runtime
panic when indexing is performed.

You can initialize an array with the same value repeated:

```rust
let zeros = [0; 5]; // [0, 0, 0, 0, 0]
```

Arrays have a fixed length. Later, learn `Vec<T>` when you need a
growable collection.

### 5.7 String literals and `&str`

A string literal such as `"Hello"` has the type `&'static str`, commonly
written in examples as `&str` when the lifetime can be inferred.

```rust
fn main() {
    let language: &str = "Rust";
    println!("Learning {language}");
}
```

This is an introduction only. Rust has both string slices (`str`/`&str`)
and owned, growable `String` values. Their differences are important and
will be studied with ownership and borrowing.

---

## 6. Functions

Functions let you organize reusable behavior. Rust function definitions
begin with `fn`.

### 6.1 A function without parameters

```rust
fn greet() {
    println!("Hello from Rust!");
}

fn main() {
    greet();
}
```

### 6.2 Parameters and return types

Rust requires parameter types and allows an explicit return type after
`->`.

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let result = add(10, 20);
    println!("Result: {result}");
}
```

- `fn` declares a function.
- `add` is the function name.
- `a: i32` and `b: i32` are typed parameters.
- `-> i32` declares the return type.
- `a + b` is the final expression and is returned implicitly.

### 6.3 Explicit return

You can use `return`:

```rust
fn add(a: i32, b: i32) -> i32 {
    return a + b;
}
```

For a simple final expression, Rust code commonly omits `return` and the
semicolon.

### 6.4 Statements and expressions

This distinction is fundamental in Rust:

- A **statement** performs an action and does not return a value.
- An **expression** evaluates to a value.

```rust
fn main() {
    let x = 10;       // `let` declaration is a statement
    let y = x + 5;    // `x + 5` is an expression

    println!("{y}");
}
```

A semicolon at the end of an expression turns it into a statement and
discards the expression's value.

### 6.5 Function with multiple parameters

```rust
fn calculate_total(price: f64, quantity: u32) -> f64 {
    price * quantity as f64
}

fn main() {
    let total = calculate_total(99.50, 3);
    println!("Total: {total}");
}
```

The `as f64` expression converts the quantity to `f64` for this
calculation. For real financial applications, use an appropriate exact
representation rather than binary floating-point for currency.

---

## 7. Control flow

### 7.1 `if`, `else if`, and `else`

```rust
fn main() {
    let age = 22;

    if age >= 18 {
        println!("Adult");
    } else {
        println!("Minor");
    }
}
```

Rust conditions must be Boolean expressions. Unlike JavaScript, Rust
does not treat non-Boolean values such as `1` or non-empty strings as
true conditions.

Multiple branches:

```rust
fn main() {
    let score = 82;

    if score >= 90 {
        println!("Grade A");
    } else if score >= 75 {
        println!("Grade B");
    } else if score >= 60 {
        println!("Grade C");
    } else {
        println!("Needs improvement");
    }
}
```

### 7.2 `if` as an expression

An `if` expression can produce a value:

```rust
fn main() {
    let age = 22;

    let category = if age >= 18 {
        "Adult"
    } else {
        "Minor"
    };

    println!("Category: {category}");
}
```

Both branches must produce compatible types.

### 7.3 `loop`

`loop` repeats indefinitely until it is stopped with `break`.

```rust
fn main() {
    let mut count = 0;

    loop {
        count += 1;

        if count == 5 {
            break;
        }

        println!("{count}");
    }
}
```

A `loop` can return a value using `break value`:

```rust
fn main() {
    let result = loop {
        break 42;
    };

    println!("Result: {result}");
}
```

### 7.4 `while`

A `while` loop repeats while its condition is true:

```rust
fn main() {
    let mut count = 1;

    while count <= 5 {
        println!("{count}");
        count += 1;
    }
}
```

### 7.5 `for`

A `for` loop iterates over an iterator or range:

```rust
fn main() {
    for number in 1..6 {
        println!("{number}");
    }
}
```

`1..6` includes 1 and excludes 6.

Use `1..=6` to include both endpoints:

```rust
for number in 1..=6 {
    println!("{number}");
}
```

You can iterate over an array:

```rust
fn main() {
    let numbers = [10, 20, 30];

    for number in numbers {
        println!("{number}");
    }
}
```

---

## 8. Useful formatting with `println!`

Rust's `println!` is a macro. It supports formatting values in several
ways.

```rust
fn main() {
    let name = "Suraj";
    let age = 22;

    println!("Name: {}", name);
    println!("Age: {}", age);

    // Capture variables directly in the format string:
    println!("Name: {name}, Age: {age}");
}
```

Useful formatting examples:

```rust
fn main() {
    let number = 42;
    let pi = 3.14159;

    println!("Number: {number}");
    println!("Debug: {number:?}");
    println!("Pi to two decimal places: {pi:.2}");
}
```

- `{}` uses `Display` formatting.
- `{:?}` uses `Debug` formatting.
- `{:.2}` displays two digits after the decimal point.

---

## 9. Practical exercises

Try each exercise yourself before looking at a solution. Create a
separate Cargo project for each exercise, or organize them as separate
functions in one project.

### Exercise 1 --- Variables

Create variables for: - Your name. - Your age. - Your CGPA. - Whether
you are learning Rust.

Print all four values using `println!`.

**Requirements:** - Use appropriate types. - Use an explicit type
annotation for at least two variables. - Use readable output labels.

### Exercise 2 --- Mutability

1.  Create a mutable variable named `score` with an initial value of
    `100`.
2.  Add `50` to it.
3.  Print the updated score.

**Expected output:**

```text
Updated score: 150
```

### Exercise 3 --- Functions

Create this function:

```rust
fn calculate_total(price: f64, quantity: u32) -> f64
```

It should calculate the total price.

Test it using a price of `99.50` and quantity `3`.

**Expected mathematical result:** `298.50`

### Exercise 4 --- Positive, negative, or zero

Write a program that: 1. Stores an integer. 2. Checks whether it is
positive, negative, or zero. 3. Prints the correct message.

Test all three cases.

### Exercise 5 --- Student result calculator

Build a simple student result calculator.

**Requirements:** - Store a student's name. - Store marks for five
subjects. - Calculate total marks. - Calculate the percentage, assuming
each subject is out of 100. - Determine pass or fail using an overall
percentage threshold of 40%. - Print a formatted result.

**Suggested test data:**

Subject Marks

---

Mathematics 85
Physics 78
Chemistry 82
Computer Science 95
English 80

**Expected total:** 420 out of 500\
**Expected percentage:** 84%

For this exercise, use an array for the marks and a loop to calculate
the total.

---

## 10. Knowledge check

Answer these questions without looking back at the explanations:

1.  What is Rust, and what problems is it designed to address?
2.  What is the difference between `rustc`, Cargo, and `rustup`?
3.  Why does a Windows MSVC Rust build need `link.exe`?
4.  Are Rust variables mutable by default?
5.  What is the difference between `let`, `let mut`, and `const`?
6.  What is shadowing?
7.  What is the difference between `i32` and `u32`?
8.  What is the difference between a tuple and an array?
9.  What does `-> i32` mean in a function declaration?
10. What is the difference between a statement and an expression?
11. What is the difference between `1..5` and `1..=5`?
12. Why must an `if` condition evaluate to a Boolean?

---

## 11. Daily practice commands

Run these from your Cargo project directory in PowerShell:

```powershell
# Check code for compilation errors
cargo check

# Build the project
cargo build

# Run the project
cargo run

# Build optimized release output
cargo build --release

# Format Rust code
cargo fmt

# Check code with Clippy
cargo clippy

# Run tests
cargo test

# Generate and open documentation
cargo doc --open
```

Recommended workflow:

```powershell
cargo fmt
cargo check
cargo clippy
cargo run
```

---

## 12. Day 1 completion checklist

- [ ] I can explain what Rust is and where it is used.
- [ ] I understand the basic compilation pipeline.
- [ ] I know the roles of `rustc`, Cargo, `rustup`, and the linker.
- [ ] I can create and run a Cargo project.
- [ ] I understand `Cargo.toml` and `Cargo.lock`.
- [ ] I understand immutable and mutable variables.
- [ ] I can use constants and shadowing.
- [ ] I understand integer, floating-point, Boolean, and character
      types.
- [ ] I can use tuples and arrays.
- [ ] I can write functions with parameters and return types.
- [ ] I understand statements and expressions.
- [ ] I can use `if`, `loop`, `while`, and `for`.
- [ ] I have attempted all five exercises.
- [ ] I have run `cargo fmt`, `cargo check`, and `cargo clippy`.

---

## 13. What's next? --- Day 2

### Ownership, borrowing, and references

Day 2 will cover one of Rust's most important features:

1.  Stack memory and heap memory.
2.  Ownership rules.
3.  Move semantics.
4.  The `Copy` and `Clone` traits.
5.  References and borrowing.
6.  Mutable and immutable references.
7.  Dangling references.
8.  How the borrow checker works.
9.  Comparing Rust ownership with C++ move semantics and
    garbage-collected languages.

**Do not rush into Day 2 until you are comfortable writing and running
the Day 1 exercises.**

---

## Recommended official resources

- [The Rust Programming Language --- The Rust
  Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rust Standard Library
  Documentation](https://doc.rust-lang.org/std/)
- [Rustlings Exercises](https://github.com/rust-lang/rustlings)
- [Cargo Book](https://doc.rust-lang.org/cargo/)

---

**End of Day 1 --- Rust Fundamentals**

_Learn the concepts, write the code, read compiler errors, and practice
until the fundamentals become natural._
