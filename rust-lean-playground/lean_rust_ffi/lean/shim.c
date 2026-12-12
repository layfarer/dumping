// C shim between Lean and Rust.
// Lean objects stay on this side and only raw pointers and integers cross into Rust.
#include <lean/lean.h>
#include <stdint.h>
#include <stddef.h>

// Implemented in rust/src/lib.rs.
extern uint8_t rvm_run(const uint8_t *ptr, size_t len, int64_t *out);

// Runs the Rust VM on a borrowed ByteArray.
// Returns `none` on any failure and `some n` on success.
LEAN_EXPORT lean_obj_res shim_rvm_run(b_lean_obj_arg code) {
    int64_t out = 0;
    uint8_t status = rvm_run(lean_sarray_cptr(code), lean_sarray_size(code), &out);
    if (status != 0) {
        return lean_box(0);
    }
    lean_object *some = lean_alloc_ctor(1, 1, 0);
    lean_ctor_set(some, 0, lean_int64_to_int(out));
    return some;
}
