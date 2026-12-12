//! Stack VM exposed over a C ABI.
//! Lean reaches `rvm_run` through a thin C shim.
//! Bytecode is a sequence of 9 byte records.
//! Byte 0 is the opcode and bytes 1 to 8 hold a little endian i64 operand.
//! The operand is ignored for `ADD` and `MUL`.

/// SUCCESS
pub const STATUS_OK: u8 = 0;
/// An operator found fewer than two values on the stack.
pub const STATUS_UNDERFLOW: u8 = 1;
/// An arithmetic operation overflowed i64
pub const STATUS_OVERFLOW: u8 = 2;
/// The byte stream is malformed
pub const STATUS_BAD_BYTECODE: u8 = 3;
// The program ended with a stack that does not hold exactly one value.
pub const STATUS_BAD_STACK: u8 = 4;

const OP_PUSH: u8 = 0;
const OP_ADD: u8 = 1;
const OP_MUL: u8 = 2;

const PAYLOAD_LEN: usize = size_of::<i64>();
const RECORD_LEN: usize = 1 + PAYLOAD_LEN;

/// Safe core of the VM.
/// Return the final value, or one of the `STATUS_*` codes on failure.
pub fn run(code: &[u8]) -> Result<i64, u8> {
    if !code.len().is_multiple_of(RECORD_LEN) {
        return Err(STATUS_BAD_BYTECODE);
    }
    let mut stack: Vec<i64> = Vec::new();
    for rec in code.as_chunks::<RECORD_LEN>().0 {
        match rec[0] {
            OP_PUSH => {
                let bytes: [u8; PAYLOAD_LEN] =
                    rec[1..].try_into().map_err(|_| STATUS_BAD_BYTECODE)?;
                stack.push(i64::from_le_bytes(bytes));
            }
            OP_ADD | OP_MUL => {
                let a = stack.pop().ok_or(STATUS_UNDERFLOW)?;
                let b = stack.pop().ok_or(STATUS_UNDERFLOW)?;
                let r = if rec[0] == OP_ADD {
                    b.checked_add(a)
                } else {
                    b.checked_mul(a)
                };
                stack.push(r.ok_or(STATUS_OVERFLOW)?);
            }
            _ => return Err(STATUS_BAD_BYTECODE),
        }
    }

    match stack.as_slice() {
        [v] => Ok(*v),
        _ => Err(STATUS_BAD_STACK),
    }
}

/// C entry point called from the Lean shim.
/// On success it writes the result to `out` and returns `STATUS_OK`.
/// Otherwise it returns a failure status and leaves `out` untouched.
///
/// # Safety
///
/// `ptr` must be valid for reads of `len` bytes, unless `len` is zero.
/// `out` must be valid for a write of one i64.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rvm_run(ptr: *const u8, len: usize, out: *mut i64) -> u8 {
    if out.is_null() || (ptr.is_null() && len != 0) {
        return STATUS_BAD_BYTECODE;
    }
    let code: &[u8] = if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    match run(code) {
        Ok(v) => {
            unsafe {
                *out = v;
            }
            STATUS_OK
        }
        Err(status) => status,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(op: u8, n: i64) -> Vec<u8> {
        let mut v = vec![op];
        v.extend_from_slice(&n.to_le_bytes());
        v
    }

    #[test]
    fn run_postfix_program() {
        let mut code = Vec::new();
        for r in [
            rec(OP_PUSH, 2),
            rec(OP_PUSH, 3),
            rec(OP_PUSH, 4),
            rec(OP_PUSH, 5),
            rec(OP_ADD, 0),
            rec(OP_MUL, 0),
            rec(OP_ADD, 0),
        ] {
            code.extend(r);
        }
        assert_eq!(run(&code), Ok(29));
    }

    #[test]
    fn reports_overflow() {
        let mut code = rec(OP_PUSH, i64::MAX);
        code.extend(rec(OP_PUSH, 1));
        code.extend(rec(OP_ADD, 0));
        assert_eq!(run(&code), Err(STATUS_OVERFLOW));
    }

    #[test]
    fn reports_underflow_and_bad_input() {
        assert_eq!(run(&rec(OP_ADD, 0)), Err(STATUS_UNDERFLOW));
        assert_eq!(run(&[0u8; 5]), Err(STATUS_BAD_BYTECODE));
        assert_eq!(run(&rec(9, 0)), Err(STATUS_BAD_BYTECODE));
        assert_eq!(run(&[]), Err(STATUS_BAD_STACK));
    }

    #[test]
    fn c_abi_roundtrip() {
        let code = rec(OP_PUSH, -7);
        let mut out: i64 = 0;
        let status = unsafe { rvm_run(code.as_ptr(), code.len(), &mut out) };
        assert_eq!(status, STATUS_OK);
        assert_eq!(out, -7);
    }
}
