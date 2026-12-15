//! Lesson 03: monomorphization (static dispatch) vs trait objects (dynamic dispatch).
//!
//! Generics: the compiler emits one copy of the function per concrete type.
//! `dyn Trait`: one copy of the function, methods are found through a vtable.

use std::{any::type_name, mem::size_of};

trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &'static str;
}

struct Circle(f64);
struct Square(f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
    fn name(&self) -> &'static str {
        "circle"
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn name(&self) -> &'static str {
        "square"
    }
}

/// Static dispatch: calls can be inlined, but binary size grows with each `S`.
fn print_static<S: Shape>(shape: &S) {
    println!("static  [{}] area = {:.2}", type_name::<S>(), shape.area());
}

/// Dynamic dispatch: `&dyn Shape` is a fat pointer (data, vtable).
fn print_dynamic(shape: &dyn Shape) {
    println!("dynamic [{}] area = {:.2}", shape.name(), shape.area());
}

/// A generic slice is homogeneous: all elements share the same `S`.
fn total_static<S: Shape>(shapes: &[S]) -> f64 {
    shapes.iter().map(Shape::area).sum()
}

/// Trait objects allow a heterogeneous collection.
fn total_dynamic(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    print_static(&Circle(1.0));
    print_static(&Square(2.0));
    print_dynamic(&Circle(1.0));

    println!("same type : {:.2}", total_static(&[Square(1.0), Square(2.0)]));

    let mixed: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
    println!("mixed     : {:.2}", total_dynamic(&mixed));

    println!("&Circle    = {} bytes", size_of::<&Circle>());
    println!("&dyn Shape = {} bytes", size_of::<&dyn Shape>());

    // Turbofish picks `T` when inference has nothing to go on.
    let n = "42".parse::<u32>().expect("literal is a valid u32");
    println!("parsed {n}");
}
