# 1. *mlog* semantics

A processor in Mindustry can hold a program up to 1000 instructions in length.

## Values

All values in a processor are one of the following types:

- `null` - Represents an empty value. Any undefined variable and out-of-bounds memory slot has this value.
- `string` - A string value (TBI is this immutable without printing to message blocks?)
- `number` - 64-bit floating point number. Also allows 32-bit bitwise arithmetic due to being able to hold 32-bit integers losslessly. Any floating point operation that would result in NaN evaluates to `null`. `true` and `false` are aliases to `1` and `0`, respectively. In all math operations excluding strict equality, all other types are coerced to `1` except for `null` which is coerced to `0`.
- `content` - A reference to a type of game object (item, liquid, unit and building types). These can be accessed by constants prefixed with `@`.
- `unit` - A handle to a controllable unit.

All mentions of these types will be in `lowercase monospace` for clarity.

## Variables

Any combination of non-whitespace characters excluding `"` is interpreted as a variable name if it doesn't parse as a number and if it isn't one of `null`, `true`, `false` or one of the built-in `content` constants prefixed with `@`. Only variables are valid targets for the result of an operation; any other expression such as a string literal or a constant will discard the result. When writing an expression in the editor, if it is not a string surrounded by quotes, any spaces are replaced with underscores `_` and any double quotes `"` are replaced with single quotes `'`

A processor can have an unlimited number of variables which effectively function as registers.

### Built-ins

Processors also have a number of built-in variables prefixed with `@`. While most are read-only, the program counter `@counter` represents the processor's current execution position and is read/write. Its value is incremented before an instruction is executed, so at the start of instruction execution it always points to the next instruction. This enables returns from subroutines to callers anywhere with the following pattern:

```
op add returnAddress @counter 1
jump subroutine always
print "the call will return here"
...

subroutine:
print "do some work and return"
set @counter returnAddress
```

## Memory

To allow for addressable and shareable memory, the game gives access to buildings that provide a chunk of contiguous memory to processors. As of writing, the memory buildings available in the game are the Memory Cell and Memory Bank, able to hold 64 and 512 values respectively. Each element can only hold a `number` value and the entire array is initialized to zeros when the building is placed.

Memory reads and writes are atomic operations and execute in sequential order.

## Thread safety

Because the processors lack atomic read-modify-write operations, synchronization primitives must be implemented by software in order to guarantee safe shared memory access. Safe synchronization is especially important when sharing memory between processors running at different rates.

To be investigated: execution order of instructions in multiple processors (interleaved or executed in bursts of n instructions per tick on each processor sequentially?)
