# Simple Math Language

This is a simple language, written in rust and using LLVM. Here are the main features:
1. Declare Variables
2. Apply Operations to Variables
3. Print Variables

The File Extension is `.sm`. For compiling to executables use `smc`.

## Supported Operations

- `+` for addition
- `-` for subtraction
- `*` for multiplication
- `/` for divison
- `^x` for power

## Examples

Assign a Variable the value of two other Variables

```sm
x = 25
y = 8
z = x + y 

print(z)
```
---

Assign Variables:

```sm
x = 10
y = 5
```

---

Print Variable:

```sm
x = 3

print(x)
```