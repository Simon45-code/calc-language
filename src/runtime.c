#include <stdio.h>
#include <stdint.h>

// Runtime support for the calc language. Functions here are declared in the
// generated LLVM IR (see `declare_runtime` in src/modules/builder.rs) and
// linked in when the compiled program is built.

// `print` matches the IR declaration `void print(i64)`.
void print(int64_t value) {
    printf("%lld\n", (long long)value);
}
