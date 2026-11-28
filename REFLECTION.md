# CA3 Reflection – Exponentiation Extension

## Question 1: Short-Circuit Evaluation of Logical Operators

In `src/interpreter.rs` (lines 169–189), the `Expr::Logical` expression implements short-circuit evaluation for the logical `and` and `or` operators. The interpreter first evaluates the left operand and stores its result in `left_value`. It then checks which logical operator is being used.

For `or`, if the left operand is truthy, the interpreter immediately returns its value without evaluating the right operand. If the left operand is falsey, it evaluates and returns the right operand. For `and`, if the left operand is falsey, it immediately returns that value without evaluating the right operand. Otherwise, it evaluates and returns the right operand.

For example, `nil or "fallback"` returns `"fallback"` because `nil` is falsey. Similarly, `0 and 1` returns `1` because `0` is truthy, so the right operand is evaluated. Returning only `true` or `false` could pass tests that use logical expressions as conditions, but it would fail tests that print, assign or return their actual values. Kobo requires the original operand value, not a Boolean conversion.

## Question 2: Resolver Lookup and Compiler Scope Cleanup

In `src/resolver.rs`, the `lookup()` function (line 100) searches through the resolver's local variables in reverse order to find the nearest matching initialised variable. When it finds one, it records the variable's local slot and scope depth using `Resolved::Local`. If no matching local variable is found, it returns `Resolved::Global`. Searching in reverse order allows the resolver to find the most recently declared matching variable, which is important when variables have the same name in nested scopes.

In `src/compiler.rs`, the `end_scope()` function (line 296) writes an `Op::Pop` instruction for every local variable leaving the scope. Resolving names to local slots at compile time makes the VM faster because it can access local variables directly instead of repeatedly searching for variable names at runtime.

If too few `Pop` instructions are emitted, values belonging to a finished scope remain on the VM stack and can interfere with later operations or local variable access. Phase 4 catches this problem because it tests the bytecode compiler and VM, including stack discipline and local slot allocation. Phase 3 does not catch this particular VM stack-cleanup problem because it tests the tree-walking interpreter, which does not use the VM's bytecode stack. The resolver's scope-ending logic is also visible in `src/resolver.rs` (lines 54 and 139).

## Question 3: Exponentiation Extension and Bytecode Implementation

My assigned CA3 extension was exponentiation using the `^` operator because my matriculation number ends in 6. I added `Caret` to the token definitions in `src/token.rs` (lines 17 and 65) and added the scanning rule for `^` in `src/scanner.rs` (line 72). In `src/parser.rs` (lines 327–333), I implemented the `power()` parsing function. It makes exponentiation right-associative, so `2 ^ 3 ^ 2` is interpreted as `2 ^ (3 ^ 2)`, producing `512`. It also gives exponentiation higher precedence than multiplication and division. Unary minus has lower precedence, so `-2 ^ 2` is interpreted as `-(2 ^ 2)`, producing `-4`.

The tree-walking interpreter performs exponentiation using `powf()` in `src/interpreter.rs` (line 210). The bytecode path required additional work: I added `Power` to `src/chunk.rs` (line 47), mapped `Caret` to `Op::Power` in `src/compiler.rs` (line 245), added the `POWER` disassembly name in `src/disassembler.rs` (line 64), and implemented the operation in `src/vm.rs` (lines 191–192). This was necessary so that the VM could execute the new operation rather than only the interpreter supporting it.

I tested the extension with three golden test files covering basic exponentiation, right-associativity and precedence. All three passed in interpreter mode and VM mode. The existing phase 1–4 tests also passed.

**Git history:** My CA3 implementation commit is `d45fd5e251bee435c72ecad6c8e595354de83259` (`Implement exponentiation extension for CA3`). The preceding interpreter commit is `fec53b2083cba71cc42554fc78ec1f9ad66a9018` (`Complete interpreter and resolver`). The earlier commit predates the extension and does not contain an incorrect version of the exponentiation line. Therefore, I cannot honestly quote a wrong version of that line from the earlier commit or claim that these two commits show a correction. The requested wrong-and-fixed commit evidence is a limitation of my development history.