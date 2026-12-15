//! Compile-time lessons: code that MUST be rejected by the compiler.
//!
//! Every block below is a `compile_fail` doctest with its expected error code.
//! `cargo test --doc` passes only if each one still fails to compile.
//! To read the real diagnostic, remove `compile_fail,E....` and run it again.
//!
//! # 1. Using a capability the bounds do not promise
//! ```compile_fail,E0369
//! fn bigger<T>(a: T, b: T) -> bool { a > b }
//! ```
//!
//! # 2. A borrow that outlives its owner
//! ```compile_fail,E0597
//! let r;
//! {
//!     let s = String::from("temp");
//!     r = &s;
//! }
//! println!("{r}");
//! ```
//!
//! # 3. Returning a reference to a local
//! ```compile_fail,E0515
//! fn dangle<'a>() -> &'a str {
//!     let s = String::from("local");
//!     &s
//! }
//! ```
//!
//! # 4. Mutating while borrowed
//! ```compile_fail,E0502
//! let mut v = vec![1];
//! let head = &v[0];
//! v.push(2);
//! println!("{head}");
//! ```
//!
//! # 5. Invariance of `&mut T`
//! ```compile_fail,E0597
//! fn overwrite<'a>(slot: &mut &'a str, value: &'a str) { *slot = value; }
//! let mut slot: &'static str = "forever";
//! {
//!     let short = String::from("short");
//!     overwrite(&mut slot, &short);
//! }
//! println!("{slot}");
//! ```
//!
//! # 6. Borrowing into a thread that may outlive the caller
//! ```compile_fail,E0373
//! let data = vec![1];
//! std::thread::spawn(|| println!("{}", data.len()));
//! ```
//!
//! # 7. Const generic dimension mismatch
//! ```compile_fail,E0308
//! fn same<const N: usize>(_: [u8; N], _: [u8; N]) {}
//! same([0; 2], [0; 3]);
//! ```

