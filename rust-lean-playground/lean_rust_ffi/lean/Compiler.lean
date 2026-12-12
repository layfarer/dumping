/-!
Expression compiler targeting a stack VM, together with its correctness proof.
The design mirrors src/main.rs one to one.
The only difference is the number type. Lean uses unbounded `Int`, while Rust uses `i64` with checked arithmetic.
-/

/-- Source-level expression tree. -/
inductive Expr where
  | num : Int → Expr
  | add : Expr → Expr → Expr
  | mul : Expr → Expr → Expr

/-- Stack VM instruction. -/
inductive Instr where
  | push : Int → Instr
  | add : Instr
  | mul : Instr

/-- Reference semantics of an expression. -/
def eval : Expr → Int
  | .num n   => n
  | .add a b => eval a + eval b
  | .mul a b => eval a * eval b

/-- Runs a program on a given stack.
Returns `none` on stack underflow. -/
def exec : List Instr → List Int → Option (List Int)
  | [],           s           => some s
  | .push n :: p, s           => exec p (n :: s)
  | .add :: p,    a :: b :: s => exec p ((b + a) :: s)
  | .mul :: p,    a :: b :: s => exec p ((b * a) :: s)
  | _,            _           => none

/-- Compiles an expression to postfix bytecode.
For a binary node the output is the left code, then the right code, then the operator. -/
def compile : Expr → List Instr
  | .num n   => [.push n]
  | .add a b => compile a ++ compile b ++ [.add]
  | .mul a b => compile a ++ compile b ++ [.mul]

/-- Generalized correctness lemma.
Running `compile e` followed by any continuation `p` is the same as pushing `eval e` and then running `p`.
The statement is quantified over `p` and `s` so that the induction hypotheses are strong enough. -/
theorem exec_compile (e : Expr) :
    ∀ (p : List Instr) (s : List Int),
      exec (compile e ++ p) s = exec p (eval e :: s) := by
  induction e with
  | num n =>
      intro p s
      simp [compile, eval, exec]
  | add a b iha ihb =>
      intro p s
      simp [compile, eval, exec, List.append_assoc, iha, ihb]
  | mul a b iha ihb =>
      intro p s
      simp [compile, eval, exec, List.append_assoc, iha, ihb]

/-- Main theorem.
Running the compiled program on an empty stack yields exactly the value of the expression. -/
theorem compile_correct (e : Expr) :
    exec (compile e) [] = some [eval e] := by
  have h := exec_compile e [] []
  rw [List.append_nil] at h
  exact h

-- Sanity check. The expected result is `some [29]`.
#eval exec (compile (.add (.num 2) (.mul (.num 3) (.add (.num 4) (.num 5))))) []
