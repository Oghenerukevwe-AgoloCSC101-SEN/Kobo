# CA3 Reflection – Exponentiation Extension

## Question 1: Short-Circuit Evaluation of Logical Operators

In `src/interpreter.rs` (lines 169–189), the `Expr::Logical` expression implements short-circuit evaluation for the logical `and` and `or` operators. The interpreter first evaluates the left operand and stores its result in `left_value`. It then checks which logical operator is being used.

For `or`, if the left operand is truthy, the interpreter immediately returns its value without evaluating the right operand. If the left operand is falsey, it evaluates and returns the right operand. For `and`, if the left operand is falsey, it immediately returns that value without evaluating the right operand. Otherwise, it evaluates the right operand.

This is called short-circuit evaluation because the second operand is only evaluated when necessary. It improves efficiency by avoiding unnecessary computation. It can also prevent errors or unwanted side effects that might occur if an unnecessary right-hand expression were evaluated. The implementation returns the actual operand value rather than converting every logical result into a Boolean.

## Question 2: Resolver Lookup and Compiler Scope Cleanup

In `src/resolver.rs`, the `lookup()` function (line 100) searches through the resolver's local variables in reverse order to find the nearest matching initialised variable. When it finds one, it records the variable's local slot and scope depth using `Resolved::Local`. If no matching local variable is found, it returns `Resolved::Global`. Searching in reverse order allows the resolver to find the most recently declared matching variable, which is important when variables have the same name in nested scopes.

In `src/compiler.rs`, the `end_scope()` function (line 296) writes an `Op::Pop` instruction for every local variable leaving the scope. These instructions remove local values from the VM stack when their scope ends. Using local slots is more efficient than repeatedly searching for variable names at runtime because the compiler can access a local variable directly by its slot.

If too few `Pop` instructions are emitted, values belonging to a finished scope can remain on the stack and interfere with later operations. The golden test suite helps detect these errors by checking program output and expected behaviour. The resolver's own scope-ending logic is also visible in `src/resolver.rs` (lines 54 and 139).

## Question 3: Exponentiation Extension and Bytecode Implementation

My assigned CA3 extension was exponentiation using the `^` operator. I added `Caret` to the token definitions in `src/token.rs` (lines 17 and 65) and added the scanning rule for `^` in `src/scanner.rs` (line 72). This allows the scanner to recognise exponentiation as a separate token.

In `src/parser.rs` (lines 327–333), I implemented the `power()` parsing function. It makes exponentiation right-associative, so `2 ^ 3 ^ 2` is interpreted as `2 ^ (3 ^ 2)`, producing `512`. It also gives exponentiation higher precedence than multiplication and division. Unary minus has lower precedence, so `-2 ^ 2` is interpreted as `-(2 ^ 2)`, producing `-4`.

The interpreter performs exponentiation using `powf()` in `src/interpreter.rs` (line 210). The bytecode implementation required additional changes: I added `Power` to `src/chunk.rs` (line 47), mapped `Caret` to `Op::Power` in `src/compiler.rs` (line 245), added the `POWER` disassembly name in `src/disassembler.rs` (line 64), and implemented the operation in `src/vm.rs` (lines 191–192).

I tested the extension using three golden test files covering basic exponentiation, associativity, and precedence. All three passed in interpreter mode and VM mode. The existing phase 1–4 tests also passed, confirming that the extension did not break the earlier compiler functionality.

**Git history:** My CA3 implementation was committed as `d45fd5e` (`Implement exponentiation extension for CA3`). However, my existing history does not contain an earlier exponentiation-specific commit showing an incorrect implementation followed by a correction. I have not substituted unrelated CA2 commits or invented commit hashes. This means the requested incorrect/fixed commit evidence remains a limitation of my development history.