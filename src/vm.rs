use std::collections::HashMap;

use crate::chunk::{Bytecode, Chunk, Op};
use crate::interpreter::{RuntimeError, MAX_FRAMES};
use crate::value::Value;

/// One active function call.
struct Frame {
    function: Option<usize>,
    ip: usize,
    base: usize,
}

/// Run compiled bytecode.
pub fn run(bytecode: Bytecode) -> Result<(), RuntimeError> {
    let mut vm = Vm {
        bytecode,
        stack: Vec::new(),
        globals: HashMap::new(),
        frames: vec![Frame {
            function: None,
            ip: 0,
            base: 0,
        }],
    };

    vm.run()
}

struct Vm {
    bytecode: Bytecode,
    stack: Vec<Value>,
    globals: HashMap<String, Value>,
    frames: Vec<Frame>,
}

impl Vm {
    // ---------------------------------------------------------------------
    // Main execution loop
    // ---------------------------------------------------------------------

    fn run(&mut self) -> Result<(), RuntimeError> {
        loop {
            let function = self.frame().function;
            let ip = self.frame().ip;

            let (instruction, line) = {
                let chunk = self.chunk(function);

                if ip >= chunk.code.len() {
                    return Ok(());
                }

                (chunk.code[ip], chunk.lines[ip])
            };

            self.frame_mut().ip += 1;

            match instruction {
                // Constants and basic values
                Op::Constant(index) => {
                    let value = self.chunk(function).constants[index].clone();

                    self.stack.push(value);
                }

                Op::Nil => {
                    self.stack.push(Value::Nil);
                }

                Op::True => {
                    self.stack.push(Value::Bool(true));
                }

                Op::False => {
                    self.stack.push(Value::Bool(false));
                }

                Op::Pop => {
                    self.pop();
                }

                // Global variables
                Op::DefineGlobal(index) => {
                    let name = self.name(function, index);
                    let value = self.pop();

                    self.globals.insert(name, value);
                }

                Op::GetGlobal(index) => {
                    let name = self.name(function, index);

                    match self.globals.get(&name) {
                        Some(value) => {
                            self.stack.push(value.clone());
                        }

                        None => {
                            return Err(undefined(line, &name));
                        }
                    }
                }

                Op::SetGlobal(index) => {
                    let name = self.name(function, index);

                    if !self.globals.contains_key(&name) {
                        return Err(undefined(line, &name));
                    }

                    let value = self.peek().clone();
                    self.globals.insert(name, value);
                }

                // Local variables
                Op::GetLocal(slot) => {
                    let index = self.frame().base + slot;
                    let value = self.stack[index].clone();

                    self.stack.push(value);
                }

                Op::SetLocal(slot) => {
                    let index = self.frame().base + slot;
                    let value = self.peek().clone();

                    self.stack[index] = value;
                }

                // Equality
                Op::Equal => {
                    let (a, b) = self.pop_two();

                    self.stack.push(Value::Bool(a == b));
                }

                Op::NotEqual => {
                    let (a, b) = self.pop_two();

                    self.stack.push(Value::Bool(a != b));
                }

                // Numeric comparisons
                Op::Greater => {
                    self.compare(line, |a, b| a > b)?;
                }

                Op::GreaterEqual => {
                    self.compare(line, |a, b| a >= b)?;
                }

                Op::Less => {
                    self.compare(line, |a, b| a < b)?;
                }

                Op::LessEqual => {
                    self.compare(line, |a, b| a <= b)?;
                }

                // Arithmetic
                Op::Add => {
                    let (a, b) = self.pop_two();

                    match (a, b) {
                        (Value::Number(a), Value::Number(b)) => {
                            self.stack.push(Value::Number(a + b));
                        }

                        (Value::Str(a), Value::Str(b)) => {
                            self.stack.push(Value::Str(a + &b));
                        }

                        _ => {
                            return Err(error(
                                line,
                                "Operands must be two numbers or two strings.",
                            ));
                        }
                    }
                }

                Op::Subtract => {
                    self.arith(line, |a, b| a - b)?;
                }

                Op::Multiply => {
                    self.arith(line, |a, b| a * b)?;
                }

                Op::Power => {
                    self.arith(line, |a, b| a.powf(b))?;
                }

                Op::Divide => {
                    let (a, b) = self.numbers(line)?;

                    if b == 0.0 {
                        return Err(error(line, "Division by zero."));
                    }

                    self.stack.push(Value::Number(a / b));
                }

                // Unary operators
                Op::Not => {
                    let value = self.pop();

                    self.stack.push(Value::Bool(!value.is_truthy()));
                }

                Op::Negate => match self.pop() {
                    Value::Number(number) => {
                        self.stack.push(Value::Number(-number));
                    }

                    _ => {
                        return Err(error(line, "Operand must be a number."));
                    }
                },

                // Output
                Op::Print => {
                    println!("{}", self.pop());
                }

                // Jumps and control flow
                Op::Jump(target) => {
                    self.frame_mut().ip = target;
                }

                Op::JumpIfFalse(target) => {
                    if !self.peek().is_truthy() {
                        self.frame_mut().ip = target;
                    }
                }

                // Function calls
                Op::Call(argc) => {
                    self.call(argc, line)?;
                }

                // Function return
                Op::Return => {
                    let result = self.pop();

                    let frame = self.frames.pop().expect("a frame is always running");

                    // Returning from the script ends execution.
                    if frame.function.is_none() {
                        return Ok(());
                    }

                    // Remove the function's callee, arguments and locals.
                    self.stack.truncate(frame.base - 1);

                    // Give the returned value to the caller.
                    self.stack.push(result);
                }
            }
        }
    }

    // ---------------------------------------------------------------------
    // Function calls
    // ---------------------------------------------------------------------

    fn call(&mut self, argc: usize, line: usize) -> Result<(), RuntimeError> {
        let callee_index = self.stack.len() - argc - 1;

        let function_index = match &self.stack[callee_index] {
            Value::Function { index, .. } => *index,

            _ => {
                return Err(error(line, "This value is not a function."));
            }
        };

        let expected = self.bytecode.functions[function_index].arity;

        if expected != argc {
            return Err(error(
                line,
                &format!("Expected {} arguments but got {}.", expected, argc),
            ));
        }

        if self.frames.len() - 1 >= MAX_FRAMES {
            return Err(error(line, "Stack overflow."));
        }

        // Arguments already occupy the first local slots.
        self.frames.push(Frame {
            function: Some(function_index),
            ip: 0,
            base: callee_index + 1,
        });

        Ok(())
    }

    // ---------------------------------------------------------------------
    // Primitive helpers
    // ---------------------------------------------------------------------

    fn chunk(&self, function: Option<usize>) -> &Chunk {
        match function {
            None => &self.bytecode.script,
            Some(index) => &self.bytecode.functions[index],
        }
    }

    fn name(&self, function: Option<usize>, index: usize) -> String {
        self.chunk(function).constants[index].to_string()
    }

    fn frame(&self) -> &Frame {
        self.frames.last().expect("a frame is always running")
    }

    fn frame_mut(&mut self) -> &mut Frame {
        self.frames.last_mut().expect("a frame is always running")
    }

    fn pop(&mut self) -> Value {
        self.stack.pop().expect("the compiler balances the stack")
    }

    fn peek(&self) -> &Value {
        self.stack.last().expect("the compiler balances the stack")
    }

    fn pop_two(&mut self) -> (Value, Value) {
        let b = self.pop();
        let a = self.pop();

        (a, b)
    }

    fn numbers(&mut self, line: usize) -> Result<(f64, f64), RuntimeError> {
        match self.pop_two() {
            (Value::Number(a), Value::Number(b)) => Ok((a, b)),

            _ => Err(error(line, "Operands must be numbers.")),
        }
    }

    fn arith(&mut self, line: usize, operation: fn(f64, f64) -> f64) -> Result<(), RuntimeError> {
        let (a, b) = self.numbers(line)?;

        self.stack.push(Value::Number(operation(a, b)));

        Ok(())
    }

    fn compare(
        &mut self,
        line: usize,
        operation: fn(f64, f64) -> bool,
    ) -> Result<(), RuntimeError> {
        let (a, b) = self.numbers(line)?;

        self.stack.push(Value::Bool(operation(a, b)));

        Ok(())
    }
}

// -------------------------------------------------------------------------
// Runtime errors
// -------------------------------------------------------------------------

fn undefined(line: usize, name: &str) -> RuntimeError {
    error(line, &format!("Variable '{}' is not defined.", name))
}

fn error(line: usize, message: &str) -> RuntimeError {
    RuntimeError {
        line,
        message: message.to_string(),
    }
}
