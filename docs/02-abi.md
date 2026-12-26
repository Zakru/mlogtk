# 2. ABI

This document specifies the ABI (kind of a misnomer as the assembly only exists in text format, but it's the closest analogue) that the high-level language compiler output conforms to.

## Variable allocation

Local variables and return values can be given any names, and especially parameters, return addresses and return values should have unique names to maximize potential optimizations, considering the lack of a limit on the number of variables. Other than that, local variable names may be reused in non-overlapping scopes, though globally unique names shouldn't be avoided for the sake of arbitrarily reducing variable count.

## Stack

A stack is a data structure that values can be pushed onto and popped off of arbitrarily.

Due to the abundance of processor variables, the concept of a stack isn't as relevant as it is in most hardware architectures, and in fact the base ISA doesn't have native support for stacks.

The only case where the ABI is concerned with stacks is non-inlined recursive function calls. For these, a call stack must be defined. This ABI spec does not define how the stack must work; each subroutine must provide its own mechanism to push and pop stack frames. Stack capacity and overflow behavior is implementation-defined.

```c
// Pseudocode

// Stack definition
static building stack = cell1;
static number sp = 64;

inline void stack_push(number value) {
    sp = sp - 1;
    stack.write(sp, value);
}

inline number stack_pop() {
    number value = stack.read(sp);
    sp = sp + 1;
    return value;
}

// In the HLL, recursive functions must explicitly define a
// mechanism to push and pop stack values which will then be
// used by the compiler with
recursive(stack_push, stack_pop) number sum(number x) {
    // Computes the sum of 1+2+...+x
    if (x > 1) {
        x = x + sum(x - 1);
    }
    return x;
}
```

```
sum:
  jump else lessThanEq x 1
if:
  op sub sp sp 1
  write ret cell1 sp
  op sub sp sp 1
  write x cell1 sp

  op add ret @counter 1
  jump sum always 0 0

  read x cell1 sp
  op add sp sp 1
  read ret cell1 sp
  op add sp sp 1

  op add x x rv
else:
  set rv x
  set @counter ret
```

The stack can also be used to allocate temporary arrays and other data structures that leverage pointers:

```c
// Pseudocode
void main() {
    // Note: arrays can only store numbers
    number a[4];
    for (number i = 0; i < 4; i = i + 1) {
        a[i] = i+1;
    }

    use_it_somewhere(a);
}
```

```
  op sub sp sp 4
  set i 0
for:
  op add temp i 1
  op add a_i sp i
  write temp cell1 a_i
  op add i i 1
  jump for greaterThanEq i 4

  set arg sp
  op add ret @counter 1
  jump use_it_somewhere always 0 0

  op add sp sp 4
```

## Pointers

Pointers, fundamentally, are references to a specific slot of data. At runtime, the only pointers which can exist are indices into *memories*, and unless the *memory* is implicitly known, the index must be paired with a reference to the *memory* to have a complete pointer and not just an index. (something something pointer provenance maybe) Still, pointers to variable-backed data slots can be used if they can be resolved to a concrete variable at compile time and they aren't indexed. The former condition makes passing pointers to inlined functions trivial, though non-inlined functions can simply use value parameters and multiple return values at the ABI level to simulate this.

The following illustrates a few types of ABI pointers (assuming no inlining):

```c
void square_by_reference(number *n) {
    // This function can accept any type of pointer:
    //
    // - Backed by a memory known at runtime
    //   The compiled subroutine would take two parameters:
    //   The memory in which the data is stored and the index into it.
    //   The subroutine would read the memory, compute the result and write it.
    //
    // - Backed by a memory known at compile time
    //   The compiled subroutine would only take the index and infer the memory.
    //   The behavior would be otherwise identical.
    //
    // - Backed by a variable
    //   The compiled subroutine would take the variable's value as an argument
    //   and return the result by value. Pointer semantics would be handled by
    //   the caller.
    *n = n * n;
}

number take_second(number *array) {
    // Because this subroutine indexes into the pointer by more than 0, it
    // cannot accept a pointer to a variable, which has no concept of a "next" value.
    // It can only accept pointers to both compile-time known and unknown memory.
    // In either case, the subroutine returns a single value.
    return array[1];
}
```

Where differentiation between pointer classes is necessary, the terms *variable pointer* and (*const*/*dynamic*) *memory pointer* are used.

## Composite types

Composite types are data types composed of multiple scalar values. Scalar values are ones that a simple processor variable is capable of holding. Composite types need to be stored across multiple variables. When stored in a *memory*, they are stored across multiple data slots and must only be composed of numbers.
