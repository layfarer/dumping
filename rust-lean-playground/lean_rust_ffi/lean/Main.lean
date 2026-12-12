import Compiler
import Ffi

/-- Linear congruential generator step. -/
def lcg (s : Nat) : Nat :=
  (s * 6364136223846793005 + 1442695040888963407) % (2 ^ 64)

/-- Constants biased toward small values, with a few near the i64 limits to trigger overflow. -/
def consts : Array Int :=
  #[0, 1, 2, 3, 7, -1, -5, 10, 100, 1000, 65536, 100000,
    4611686018427387904, 9223372036854775807, -9223372036854775808]

/-- Generates a pseudo random expression of bounded depth.
Returns the expression and the next generator state. -/
def genExpr : Nat → Nat → Expr × Nat
  | 0, s =>
      let s1 := lcg s
      (.num consts[(s1 >>> 33) % consts.size]!, s1)
  | d + 1, s =>
      let s1 := lcg s
      match (s1 >>> 33) % 4 with
      | 0 => (.num consts[(lcg s1 >>> 33) % consts.size]!, lcg s1)
      | k =>
          let (a, s2) := genExpr d s1
          let (b, s3) := genExpr d s2
          (if k % 2 == 0 then .add a b else .mul a b, s3)

/-- Differential test between the Lean model and the Rust VM. -/
def main : IO UInt32 := do
  let demo : Expr := .add (.num 2) (.mul (.num 3) (.add (.num 4) (.num 5)))
  IO.println s!"demo: lean exec = {exec (compile demo) []}, rust = {rustRun (encode (compile demo))}"
  let mut seed := 42
  let mut bad := 0
  let mut overflows := 0
  let total := 5000
  for _ in [0:total] do
    let (e, next) := genExpr 4 seed
    seed := next
    let expected := evalChecked e
    let actual := rustRun (encode (compile e))
    if expected.isNone then
      overflows := overflows + 1
    if expected != actual then
      bad := bad + 1
  IO.println s!"cases: {total}, overflow: {overflows}, in range: {total - overflows}, mismatches: {bad}"
  return (if bad == 0 then 0 else 1)
