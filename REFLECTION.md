
# CA3 Reflection – Exponentiation Extension

## Question 1: Short-Circuit Evaluation of Logical Operators

In `src/interpreter.rs`, the `Expr::Logical` section (lines 169–189) implements short-circuit evaluation for the logical `and` and `or` operators.

The interpreter first evaluates the left operand and checks whether its value is truthy. For the `or` operator, if the left operand is truthy, the interpreter immediately returns that value without evaluating the right operand. If the left operand is falsey, it evaluates and returns the right operand.

For the `and` operator, the opposite happens. If the left operand is falsey, the interpreter immediately returns it without evaluating the right operand. Otherwise, it evaluates the right operand.

This behaviour is called short-circuit evaluation because the interpreter does not always need to evaluate both operands. It improves efficiency and prevents unnecessary execution of expressions. It also preserves the actual operand value rather than forcing every logical expression to return only `true` or `false`.

## Question 2: Resolver Lookup and Compiler Scope Cleanup

In `src/resolver.rs`, the `lookup()` function (line 100) searches through the resolver's local variables in reverse order to find the nearest matching initialised variable. When it finds one, it records the variable's local slot and scope depth using `Resolved::Local`. If no matching local variable is found, it returns `Resolved::Global`.

In `src/compiler.rs`, the `end_scope()` function (line 296) writes an `Op::Pop` instruction for every local variable leaving the scope. These instructions remove local values from the VM stack when their scope ends.

Using local slots is more efficient than repeatedly searching for variable names at runtime because the compiler can access a local variable directly by its slot. If the compiler emits too few `Pop` instructions, old local values can remain on the stack and interfere with later stack operations or local-variable access. The golden tests help detect these problems by checking whether the program produces the expected results.

## Question 3: Exponentiation Extension and Bytecode Implementation

My assigned CA3 extension was exponentiation using the `^` operator. I added `Caret` to the token definitions in `src/token.rs` (lines 17 and 65) and added the `^` scanning rule in `src/scanner.rs` (line 72).

In `src/parser.rs` (lines 327–333), I implemented the `power()` parsing function. It makes exponentiation right-associative and gives it higher precedence than multiplication and division. This also ensures that `-2 ^ 2` is interpreted as `-(2 ^ 2)`, producing `-4`.

The interpreter handles exponentiation using `powf()` in `src/interpreter.rs` (line 210). The bytecode implementation required additional changes: I added `Power` to `src/chunk.rs` (line 47), mapped `Caret` to `Op::Power` in `src/compiler.rs` (line 245), added the `POWER` disassembly name in `src/disassembler.rs` (line 64), and implemented the operation in `src/vm.rs` (lines 191–192).

I tested both the interpreter and VM using the extension golden tests. All three extension tests passed in both modes, and the existing phases 1–4 also passed.

**Git history note:** The current commit history does not show a genuine exponentiation-specific commit where an incorrect implementation was later fixed. I have therefore not invented commit hashes or presented unrelated CA2 commits as exponentiation fixes. The required incorrect/fixed commit pair still needs to be addressed honestly before submission.