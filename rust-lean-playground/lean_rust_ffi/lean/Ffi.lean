import Compiler

/-!
Bridge to the Rust VM.
The extern symbol `shim_rvm_run` is defined in shim.c and forwards to `rvm_run` in Rust.
-/

/-- Runs encoded bytecode on the Rust VM.
Returns `none` on underflow, overflow or malformed input. -/
@[extern "shim_rvm_run"]
opaque rustRun (code : @& ByteArray) : Option Int

/-- Encodes an `Int` as 8 little endian bytes using two's complement. -/
def i64Bytes (n : Int) : List UInt8 :=
  let u : Nat := (n % (2 ^ 64 : Int)).toNat
  (List.range 8).map fun i => UInt8.ofNat ((u >>> (8 * i)) % 256)

/-- Encodes one instruction as a 9 byte record. -/
def encodeInstr : Instr → List UInt8
  | .push n => 0 :: i64Bytes n
  | .add    => 1 :: List.replicate 8 0
  | .mul    => 2 :: List.replicate 8 0

/-- Encodes a whole program in the format expected by the Rust VM. -/
def encode (p : List Instr) : ByteArray :=
  ⟨(p.flatMap encodeInstr).toArray⟩

def i64Min : Int := -(2 ^ 63)
def i64Max : Int := 2 ^ 63 - 1

/-- Keeps a value only if it fits in i64. -/
def chk (n : Int) : Option Int :=
  if i64Min ≤ n ∧ n ≤ i64Max then some n else none

/-- Semantics with i64 overflow checks after every operation.
This is the Lean model of what the Rust VM is expected to compute. -/
def evalChecked : Expr → Option Int
  | .num n   => chk n
  | .add a b => do
      let x ← evalChecked a
      let y ← evalChecked b
      chk (x + y)
  | .mul a b => do
      let x ← evalChecked a
      let y ← evalChecked b
      chk (x * y)
