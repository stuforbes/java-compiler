# Code Review — java-compiler (branch `statement-structure`)

Covers all of `src/`, plus `tests/` where relevant. Tests pass (7 tests). `cargo clippy --all-targets` reports about 80 warnings, several of them from your own `[lints]` table.

Sections are ordered by severity. File references are `path:line`.

---

## 1. Obvious mistakes / bugs

### Parsing

x **A syntax error in a method body consumes the closing `}`.** `src/ast/statement/mod.rs:21-39`: error recovery skips forward to `;` or `}` and stops *before* it, then the `while` loop runs again. On the next pass, no statement parses at `}`, so the `else` branch calls `parser.next_token()` and consumes the brace. The parser then carries on into the rest of the class body. The loop should exit when it reaches `RightBrace`.
x **Syntax errors are recorded but never reported.** `SyntaxErrors` is written to and never read. `build_ast` returns a plain `AstClass`, so a file with errors compiles and the bad statements are silently dropped. `build_ast` should return a `Result`.
x **Errors are always recorded with line 1** (`statement/mod.rs:33`). The scanner tracks `line` but never stores it on `Token`. Store it there. `start` and `end` could go, since nothing reads them (clippy flags them as dead). Also, `u8` is too small for a line number.
x **Missing `?` operators:**
  x `statement_builder.rs:68`: `return x` with no `;` is accepted.
  x `expression_structure.rs:61`: the `[` in array access is optional, so `foo 0]` parses as array access.
  x `statement_builder.rs:53`: `find_next_expression(..)` is passed in as an `Option`, so `String x = ;` parses as an assignment with no value. The compiler then panics at `variable_assignment.rs:16`.
x **`auto_commit` gets stuck off.** `find_next_statement` sets it to `false`, and only sets it back to `true` when the token stream runs out. After a successful statement, the early `return` leaves it `false`. As written, the flag protects nothing. Either make it work properly (see §2, closure-based transactions) or remove it.
x **Leftover debug `println!("At end")`** at `parser.rs:57`. This also breaks your `print_stdout` lint.

### Scanner

x **Non-ASCII source panics.** `scanner.rs:202` advances `current_position` by 1 byte per char. The next slice of `self.source[..]` then lands mid-character, e.g. on `"café"`. Use `+= c.len_utf8()`.
x **Unknown characters are silently dropped** (`scanner.rs:106`):
  - `-1` scans as `1`.
  - `a + b` scans as `a b`.
  - Unterminated strings and out-of-range integers (`2147483648`) also disappear without any error.

### Codegen

x **The Java type `boolean` is spelled `bool`** in `symbol_table/builder.rs:35` and `method_builder.rs:124`. `array_initialisation.rs:37` correctly uses `"boolean"`.
x **Unknown types silently produce an invalid descriptor.** In `method_builder.rs:137`, `handle_non_primitive` writes nothing when `fully_resolve` returns `None`. For example, an `Object` parameter gives the descriptor `"()V"`. It should return an error, or better, reuse `MethodSymbol::descriptor()` (see §3).
x **Nested `Result`.** `call.rs:20` and `call.rs:42` return `Result<EmptyCompileResult, CompileError>`, i.e. `Result<Result<(), E>, E>`. It only works because the caller's `?` unwraps one layer. Return `EmptyCompileResult`.
x **Re-assignment allocates a new local slot.** `Statement::VariableAssignment` treats a declaration (`String x = ..`) and an assignment (`x = ..`) as the same thing. `from_variable_assignment` always calls `stack.push(name)`, so `x = "a"; x = "b";` creates two slots for `x`.
x **Local variable slots are wrong outside the `main` case:**
  - `max_locals` hard-codes 1 for the parameter count (`method_builder.rs:37`).
  - Parameters are never pushed onto `StateStack`, so `args` can't be resolved.
  - `Layer::get` numbers slots from 1 *within each layer*, so a nested layer would reuse slot 1.
  - `long` and `double` need two slots each.
- **Every value is treated as a reference:**
  - `Astore`, `Aload` and `Areturn` are used regardless of type, so `int x = 5;` or `return 5;` will fail verification.
  - Every local call uses `Invokestatic`, which is wrong for instance methods.
  - These are known limitations, but they're worth tracking because they fail silently at runtime.
- **Class access flags are never set.** `ClassFile { ..Default::default() }` leaves `access_flags` empty, so `AstClass::scope()` and `is_final()` are ignored and `ACC_SUPER` is missing. No `<init>` constructor is generated either.
- **Package name mismatch.** `java_lang::build` creates `Package::new("java/lang")`, but the class loader keys it as `"java.lang"`, and `java_io` uses `"java.io"`. It's harmless today because `name` is never read, but it will cause trouble once it is.

---

## 2. Non-idiomatic Rust

### Error handling

x **Use `From` impls instead of `wrap()`.** Add `impl From<ristretto_classfile::Error> for CompileError` and `impl From<std::io::Error> for CompileError`. Every `wrap(x)?` then becomes `x?`, and `.map_err(|e| CompileError::FileSystem(e))` disappears.
- **`EMPTY_OK` constant:** write `Ok(())` instead.
- **`read_file` panics** (`io/mod.rs`) even though `compile` returns a `Result`. Use `fs::read_to_string(path)?`, which also makes the whole `io` module unnecessary.
- **Panicking accessors and helpers:**
  - `Token::lexeme()` and `Token::literal()` panic when the value is missing. Return `Option`, or put the literal on the token type itself (`TokenType::String(&'a str)`, `TokenType::Integer(i32)`), which also removes `string_value_from` and `int_value_from`.
  - `SymbolTable::method_named` panics. Return an `Option`, and use `ok_or_else` at the call site; that also removes the `contains_method` pre-check.
  - `scope_for`, `StateMachine::on_token` and `from_variable_assignment` all panic on user input. These should become `Result`s.

### Lifetimes

- **One `'src` lifetime is enough.** The `'src: 'ast` and `'src: 'token: 'ast` chains in `statement/` and `expression/` add nothing, because every `&str` in the AST borrows from the source.
  - `AstStatementBuilder` and `Resolver::resolve_unscoped` declare a lifetime they never use (`'tokens` and `'a` respectively).
  - Remove `#[allow(clippy::needless_lifetimes)]` (`ast/mod.rs:21`, `scanner.rs:29`) and let the lifetimes be elided.
- **`AstClass::name()` returns `&str`, but `AstMethod::name()` returns `&'a str`.** Make them consistent (`&'a str`).

### Lints

- **15 `#[allow(..)]` attributes violate your own `allow_attributes` lint.** Switch to `#[expect(.., reason = "..")]` or remove the dead code. `#[allow(dead_code)]` on all of `impl SymbolTable` hides real dead code. `#[allow(unreachable_patterns)]` in `ast_test_harness.rs:134` isn't needed.

### Parser structure

- **Transactions should be closure-based.** The `start_transaction` / commit / rollback block is copy-pasted 5 times (`statement/mod.rs`, `statement_builder.rs`, and three times in `expression_structure.rs`). The `log.up()` / `log.down()` calls are inconsistent between the copies. A helper would fix both, and makes it impossible to forget a rollback:
  ```rust
  fn attempt<T>(&mut self, f: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
      let start = self.position;
      let r = f(self);
      if r.is_none() { self.position = start; }
      r
  }
  ```
- **`strum::EnumIter` is only used to try parsers in order.** A `const` slice of variants, or of `fn` pointers, does the same job without the dependency. `next_expression_from_parser_within_range` / `_excluding` then become `.iter().filter(..).find_map(..)`.
- **`SyntaxErrors` uses `RefCell` without needing it.** Give the parser a `Vec<SyntaxError>`, or pass `&mut`.
- **Indentation depth should live on the parser.** The `Log` value is threaded through every call, and a new `Log` is created for each statement. Keeping the depth on the parser is simpler. `"\t".repeat(depth)` replaces the push loop.
- **Use `!` instead of `.not()`** (`parser.rs:40`, `expression_structure.rs`).

### Scanner idioms

- `lazy_static!` HashMaps for keywords and single-character tokens: a plain `match` is simpler and faster.
- `is_alpha` / `is_digit` → `char::is_ascii_alphabetic` / `char::is_ascii_digit`.
- The `end` field duplicates `source.len()`.
- A `Peekable<CharIndices>` would also fix the UTF-8 bug.

### Dependencies

- `lazy_static` and `once_cell` can both go: `std::sync::LazyLock` replaces them, or a `const &[&str]` for the plain lists. `once_cell` is not used at all.

### Collections and API signatures

- **Builder methods:**
  - `with_statements`: use `self.statements.extend(statements)`.
  - `latest_method` / `latest_parameter`: use `.expect()` instead of a `match`.
  - `ClassBuilder::build` / `MethodBuilder::build`: use `.map(Build::build).collect()`.
- **Slices instead of `&Vec<T>`:**
  - Accessors: `methods()`, `parameters()`, `statements()` should return `&[T]`.
  - Parameters: `&Vec<AstParameter>` and `&Vec<Expression>` should be `&[T]`, and `&String` should be `&str`. This also removes the `&method_name.to_string()` allocations in `call.rs`.
  - `&Option<Expression>` should be `Option<&Expression>`.
- **Collecting `Result`s:**
  - `map_methods` (`class_builder/mod.rs:37`): use `.iter().map(..).collect::<CompileResult<Vec<_>>>()`.
  - `check_and_report_difference_option` clones both options just to unwrap them. Match on `(expected, actual)` instead.
- **Formatting:**
  - `format!("…").as_str()` passed to `log.debug(&str)`: make `debug` take `impl Display`, or use `debug!` directly.
  - `.expect(format!(..).as_str())` builds the message even on success; use `unwrap_or_else(|| panic!(..))`.
  - `"{name}.class".replace("{name}", file_name)` should be `format!("{file_name}.class")`.
  - `{:}` should be `{}`.
- **Arithmetic:** use `x += 1` instead of `x = x + 1`.

### Types and traits

- **The `use AstScope::Default` import** (`model/class_builder.rs:2`) shadows the prelude `Default` trait. Implement `Default` for `AstScope` instead (`#[derive(Default)]` with `#[default]` on the variant).
- **The homegrown `Build<T>` trait** is only ever used to call `.build()`. Plain inherent methods are clearer.
- **Constructors that just mirror enum variants:** `Statement::new_*` and `Expression::new_*` repeat the variant constructor. Write `Expression::Call { .. }` directly.
- **Duplicate `name()` methods.** `JavaClass`, `JavaField` and `JavaMethod` each have an inherent `name()` *and* a `Named::name()`, with different return lifetimes. The inherent method shadows the trait method; keep one.
- **`Rc` with nothing to share:**
  - `DataType::Array(Rc<DataType>)` should be `Box`.
  - `StateStack` is an `Rc<RefCell<Layer>>` linked list. A `Vec<Vec<String>>` (one vector per layer) is much simpler and has no `RefCell`.
  - `Layer::contains` / `Layer::get` allocate with `name.to_string()`. Use `iter().position(|d| d == name)` once.
- **`Resolver` is a unit struct with `&mut self` methods and no state.** Make them free functions.
- **`lookup_field_on_class` returns `(String, String, String)`.** Use a small named struct.
- **Access flags in `method_builder.rs:14-21`:** the nested `append_*_flag_from` calls can be a plain `let mut flags = ..; if is_static { flags |= STATIC }`. Also, `main_method_code` is used for every method; rename it to `code_attr_name`.
- **Class loader map lookups** (`class_loader.rs`):
  - `contains_key` followed by `get` / `insert` should use `entry().or_insert_with(..)` or just `get(..).and_then(..)`.
  - The hand-rolled `rfind` split in `packagify` should be `name.rsplit_once('.')`.
- **Comparison test harness.** `AstClass`, `AstMethod`, `AstParameter` and `Statement` could `#[derive(PartialEq)]` (`Expression` already does). `assert_eq!`, or the `pretty_assertions` crate, would then replace most of the 280-line comparison harness. The harness is also incomplete: it doesn't compare `scope`, `return_type_is_array`, the parameter's `is_array`, or `Return` statements, nor `IntegerLiteral`, `ArrayAccess` and `ArrayInitialisation` expressions.

---

## 3. Code in the wrong place

### Crate layout

- **`tools::counting_allocator` defines a `#[global_allocator]` in the library crate**, so every consumer, including all test binaries, gets it. Move it to `main.rs`.
- **`test_support` is a `pub mod` built into the release library.** It includes `Command::new("java")`, and it forces `ast` internals to be `pub` just for tests. Move it to `tests/common/mod.rs`, or gate it with `#[cfg(feature = "test-support")]`.
- **The binary compiles the `io` module a second time.** `main.rs:6` declares `mod io;` even though `lib.rs` already has it, and the binary never uses it; this is why `#[allow(dead_code)]` is needed. Delete it from `main.rs`. The `io` module itself only wraps `fs::read_to_string` and can go entirely.
- **`main.rs` hard-codes the sample path.** Take it from `std::env::args()`, report errors with `eprintln!`, and exit with a non-zero code on failure.
- **Ristretto types leak out of the compiler module** (this is the TODO at `lib.rs:26`). Do the serialisation inside `compiler` and return `Vec<u8>`, so ristretto stays private to `compiler`.

### Duplicated type logic

- **Type-to-descriptor logic exists three times:**
  - `symbol_table::DataType::print_descriptor`, which is correct and uses the class loader.
  - `method_builder::parameter_str*` together with `class_name_qualifier`, which keeps its own `JAVA_LANG_TYPES` list that duplicates `java::java_lang`.
  - Partly again in `array_initialisation::array_instructions_for`.

  `build_method` should use `symbol_table.method_named(name).descriptor()`. `class_name_qualifier.rs` can then be deleted.
- **Dot-to-slash conversion of class names** (`replace('.', "/")`) happens in 4 places: `JavaClass::full_name`, `DataType::print_descriptor`, `static_identifier.rs:14` and `class_name_qualifier`. Store the internal name (`java/io/PrintStream`) once on `JavaClass` and pass that around.
- **`method.return_type() == "void"`** (`method_builder.rs:60`): the compiler is re-interpreting AST strings. Use the `DataType` already held in the symbol table.

### Compiler module

- **`ObjectReference`** lives in `compiler/mod.rs` but is only used by `context`. Move it to `context`.
- **`CompilationContext::register_method`** is unused, because the symbol table is built up front. Remove it. Also, `add_class` duplicates `constant_pool_mut().add_class`; pick one.
- **Two import paths for `CompilationContext`:** `crate::compiler::CompilationContext` (re-export) and `crate::compiler::context::CompilationContext`. Pick one. `context/mod.rs:7` re-exports `StateStack`, which nothing uses.
- **The "scoped object" state is implicit and global** to `CompilationContext`. It is cleared manually in 6 places, and missing one will cause hard-to-find bugs. Have `from_expression` return the type of the value it produced (e.g. `Option<ObjectReference>` / `DataType`), and pass the receiver explicitly to the child expression.

### Naming and module layout

- **Two modules called `class_builder` doing different things:** `ast::model::class_builder` builds the AST, and `compiler::class_builder` builds the `ClassFile`. Rename the AST one, e.g. `ast::model::builder` / `AstClassBuilder`.
- **Misleading names:**
  - `Expression::StaticIdentifier` and `static_identifier.rs` also handle local variables. It's just an `Identifier`, which is what the parser already calls it.
  - `StateStack` is the local variable table, not the operand stack. `LocalVariables` would be clearer.
  - `StatementBuilder` is a statement *kind*, not a builder.
- **Module inception (clippy):** `scanner/scanner.rs`, `parser/parser.rs`, `statement/statement.rs`, `expression/expression.rs` and `class_state/class_state.rs`. Either put the contents in `mod.rs` or give the file a distinct name, e.g. `scanner/lexer.rs`.
- **`ast/log.rs`** is only used by the parser, so it belongs under `ast/parser/`.

---

## 4. Dead code / cleanup

- **Unused AST parts:**
  - `Expression::ChildIdentifier` (marked deprecated), `Variable` and `Assignment` are never produced by the parser and are `todo!()` in the compiler. `Assignment` duplicates `Statement::VariableAssignment`.
  - `Operation::Ignore`, `StateMachine::reset` and `StateMachine::initial_state` are unused.
- **Unused fields and methods:**
  - `ClassBuilder::as_static` / `as_final` and `MethodBuilder::as_final` are never called.
  - `Token::start` / `Token::end` are never read.
  - `JavaMethod::return_type` and `SymbolTable` fields are unused.
- **Commented-out code:** `ast_statement_builder.rs:43-44` and `statement/mod.rs:45-46` contain commented-out code. `tests/java_api_tests.rs` is entirely commented out.
- **`tests/compiler_tests.rs`:**
  - The `#[cfg(test)] mod tests` wrapper isn't needed in an integration test file.
  - `init_logger` / `INIT` are never used.
- **`from_string_literal` always emits `Ldc_w`.** `integer_literal` correctly chooses between `Ldc` and `Ldc_w`; do the same here.
