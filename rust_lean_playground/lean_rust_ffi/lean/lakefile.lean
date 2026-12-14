import Lake
open Lake DSL

package ffi

-- Compiles the C shim against the Lean headers.
target shim.o pkg : System.FilePath := do
  let srcJob ← inputTextFile <| pkg.dir / "shim.c"
  let oFile := pkg.buildDir / "shim.o"
  let weakArgs := #["-I", (← getLeanIncludeDir).toString]
  buildO oFile srcJob weakArgs #["-fPIC"] "cc" getLeanTrace

-- Packs the shim into a static library that Lean links automatically.
extern_lib libshim pkg := do
  let shimO ← shim.o.fetch
  let name := nameToStaticLib "shim"
  buildStaticLib (pkg.staticLibDir / name) #[shimO]

-- Library modules imported by the executable.
lean_lib Lib where
  roots := #[`Compiler, `Ffi]

-- The Rust static library must be built first with `cargo build --release`.
@[default_target]
lean_exe ffi where
  root := `Main
  moreLinkArgs := 
  if System.Platform.isOSX then
    #["-L../rust/target/release", "-lrvm"]
  else
    #["-L../rust/target/release", "-lrvm", "-lpthread", "-ldl", "-lm"]
