//! Ch03: Static dispatch vs dynamic dispatch (`dyn Trait`)
//!
//! Generic code (`T: Trait`) is resolved at compile time. A trait object
//! (`dyn Trait`) is resolved at runtime through a vtable.
#![allow(dead_code)]

use std::mem::size_of;
use std::rc::Rc;
use std::sync::Arc;

trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &'static str;
}

struct Circle(f64);
struct Rect(f64, f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
    fn name(&self) -> &'static str {
        "circle"
    }
}
impl Shape for Rect {
    fn area(&self) -> f64 {
        self.0 * self.1
    }
    fn name(&self) -> &'static str {
        "rect"
    }
}

// ---------------------------------------------------------------------------
// 1. Static dispatch: monomorphization
// ---------------------------------------------------------------------------
// The compiler emits print_static::<Circle> and print_static::<Rect> as two
// separate functions. Calls can be inlined, no indirection at runtime.
// Cost: bigger binary, and all elements of a collection must be ONE type.
fn print_static<S: Shape>(s: &S) {
    println!("[static] {} area = {:.2}", s.name(), s.area());
}

// ---------------------------------------------------------------------------
// 2. Dynamic dispatch: one function, many types
// ---------------------------------------------------------------------------
// `&dyn Shape` is a FAT pointer: (pointer to data, pointer to vtable).
// The vtable holds the method pointers plus size/align/drop for the type.
fn print_dyn(s: &dyn Shape) {
    println!("[dyn]    {} area = {:.2}", s.name(), s.area());
}

// Heterogeneous collection: only possible with trait objects (or an enum).
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

// ---------------------------------------------------------------------------
// 3. Enum alternative: closed set of types, static dispatch, no heap
// ---------------------------------------------------------------------------
enum AnyShape {
    Circle(Circle),
    Rect(Rect),
}
impl Shape for AnyShape {
    fn area(&self) -> f64 {
        match self {
            AnyShape::Circle(c) => c.area(),
            AnyShape::Rect(r) => r.area(),
        }
    }
    fn name(&self) -> &'static str {
        match self {
            AnyShape::Circle(c) => c.name(),
            AnyShape::Rect(r) => r.name(),
        }
    }
}

// ---------------------------------------------------------------------------
// 4. Inherent methods on a trait object type
// ---------------------------------------------------------------------------
// You can add methods to `dyn Shape` itself. They are NOT part of the trait,
// so implementors cannot override them.
impl dyn Shape {
    fn describe(&self) -> String {
        format!("{} with area {:.1}", self.name(), self.area())
    }
}

// ---------------------------------------------------------------------------
// 5. The hidden lifetime of `dyn Trait`
// ---------------------------------------------------------------------------
// `Box<dyn Shape>` means `Box<dyn Shape + 'static>`. To store a type that
// borrows data, say so explicitly: `Box<dyn Shape + 'a>`.
struct Labelled<'a>(&'a str);
impl Shape for Labelled<'_> {
    fn area(&self) -> f64 {
        self.0.len() as f64
    }
    fn name(&self) -> &'static str {
        "labelled"
    }
}
fn boxed<'a>(s: &'a str) -> Box<dyn Shape + 'a> {
    Box::new(Labelled(s))
}

// Add auto-trait bounds when the object must cross threads.
fn spawnable() -> Box<dyn Shape + Send + Sync> {
    Box::new(Circle(1.0))
}

fn main() {
    println!("--- static");
    print_static(&Circle(1.0));
    print_static(&Rect(2.0, 3.0));

    println!("--- dyn");
    print_dyn(&Circle(1.0)); // &Circle coerces to &dyn Shape (unsized coercion)
    print_dyn(&Rect(2.0, 3.0));

    println!("--- heterogeneous collection");
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Rect(2.0, 3.0))];
    println!("total = {:.2}", total_area(&shapes));

    println!("--- enum alternative");
    let v = [AnyShape::Circle(Circle(2.0)), AnyShape::Rect(Rect(1.0, 1.0))];
    println!("total = {:.2}", v.iter().map(|s| s.area()).sum::<f64>());

    println!("--- inherent method on dyn Shape");
    println!("{}", shapes[0].describe());

    println!("--- pointer sizes (fat vs thin)");
    println!("&Circle        = {} bytes", size_of::<&Circle>());
    println!("&dyn Shape     = {} bytes (data ptr + vtable ptr)", size_of::<&dyn Shape>());
    println!("Box<dyn Shape> = {} bytes", size_of::<Box<dyn Shape>>());

    println!("--- other smart pointers work too");
    let rc: Rc<dyn Shape> = Rc::new(Rect(1.0, 4.0));
    let arc: Arc<dyn Shape + Send + Sync> = Arc::new(Circle(0.5));
    println!("{:.2} {:.2}", rc.area(), arc.area());

    println!("--- lifetimes");
    let text = String::from("borrowed");
    let b = boxed(&text);
    println!("{}", b.area());
    println!("{:.2}", spawnable().area());

    // Rule of thumb:
    //   generics  -> speed, closed/known types, no vtable
    //   dyn Trait -> heterogeneous collections, plugins, smaller binaries,
    //                hiding concrete types behind an API
}

