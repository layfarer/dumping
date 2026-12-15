//! Thin wrapper around the OS random number generator.

/// Fills `buf` with cryptographically secure random bytes.
pub fn fill(buf: &mut [u8]) {
    getrandom::fill(buf).expect("OS RNG failed");
}
