//! Ch07: Generic traits, method name clashes, fully qualified syntax
//!
//! Question this answers: "A struct implements two traits that both have a
//! method `create`. Which one does `x.create(..)` call?"
//!
//! Answer: method lookup uses the NAME and the RECEIVER type only. It does not
//! look at argument types, so two applicable trait methods with the same name
//! is error E0034 (multiple applicable items in scope).
#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 1. Two traits, same method name
// ---------------------------------------------------------------------------
struct NewUser(&'static str);
struct NewSession(u32);

trait UserRepository {
    fn create(&self, new: NewUser) -> String;
}
trait SessionRepository {
    fn create(&self, new: NewSession) -> bool;
}

struct PgRepo;

impl UserRepository for PgRepo {
    fn create(&self, new: NewUser) -> String {
        format!("user {} created", new.0)
    }
}
impl SessionRepository for PgRepo {
    fn create(&self, new: NewSession) -> bool {
        new.0 > 0
    }
}

// Where is it NOT ambiguous?
// (a) Generic code: only the bound you wrote is visible.
fn register<R: UserRepository>(repo: &R) -> String {
    repo.create(NewUser("bob"))
}
// (b) Trait objects: only the trait's own methods are visible.
fn login(repo: &dyn SessionRepository) -> bool {
    repo.create(NewSession(7))
}

// ---------------------------------------------------------------------------
// 2. Inherent methods beat trait methods
// ---------------------------------------------------------------------------
struct Thing;
impl Thing {
    fn id(&self) -> &'static str {
        "inherent"
    }
}
trait HasId {
    fn id(&self) -> &'static str;
}
impl HasId for Thing {
    fn id(&self) -> &'static str {
        "trait"
    }
}

// ---------------------------------------------------------------------------
// 3. Associated functions (no receiver) need the `<Type as Trait>::` form
// ---------------------------------------------------------------------------
trait Animal {
    fn baby_name() -> String;
}
struct Dog;
impl Dog {
    fn baby_name() -> String {
        "Spot".into()
    }
}
impl Animal for Dog {
    fn baby_name() -> String {
        "puppy".into()
    }
}

// ---------------------------------------------------------------------------
// 4. Generic traits: one type, many impls (selected by the type parameter)
// ---------------------------------------------------------------------------
trait Convert<T> {
    fn convert(&self) -> T;
}
impl Convert<String> for i32 {
    fn convert(&self) -> String {
        format!("#{self}")
    }
}
impl Convert<f64> for i32 {
    fn convert(&self) -> f64 {
        f64::from(*self) / 2.0
    }
}

// Choosing the impl: annotate the result type, or name the trait parameter.
// `x.convert()` with no hint is error E0283 (type annotations needed).

fn main() {
    let repo = PgRepo;

    println!("--- ambiguity");
    // repo.create(NewUser("alice"));
    //      ^ error[E0034]: multiple applicable items in scope
    //      (both `UserRepository::create` and `SessionRepository::create`)

    // Fix 1: call through the trait path. `repo` becomes the first argument.
    println!("{}", UserRepository::create(&repo, NewUser("alice")));
    // Fix 2: fully qualified syntax, fully explicit.
    println!(
        "{}",
        <PgRepo as SessionRepository>::create(&repo, NewSession(1))
    );
    // Fix 3: go through a generic bound or a trait object.
    println!("{}", register(&repo));
    println!("{}", login(&repo));
    // Fix 4 (best): give the methods different names (create_user/create_session)
    // or split the repositories into separate structs.

    println!("--- inherent beats trait");
    let t = Thing;
    println!("{}", t.id()); // inherent
    println!("{}", HasId::id(&t)); // trait, explicit

    println!("--- associated functions");
    println!("{}", Dog::baby_name()); // inherent wins
    println!("{}", <Dog as Animal>::baby_name());
    // println!("{}", Animal::baby_name()); // error: cannot infer the Self type

    println!("--- generic trait");
    let n: i32 = 5;
    let s: String = n.convert(); // result type picks Convert<String>
    let f: f64 = n.convert(); // ... or Convert<f64>
    println!("{s} {f}");
    println!("{}", Convert::<String>::convert(&n)); // name the parameter
    println!("{}", <i32 as Convert<f64>>::convert(&n)); // fully qualified

    // When to use which:
    //   trait Foo<T>         : several impls per type are meaningful (From<T>, Add<Rhs>)
    //   trait Foo { type T } : exactly one answer per type (Iterator::Item)
}
