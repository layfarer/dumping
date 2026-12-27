//! Shared ownership and interior mutability: `Rc`, `Weak`, `Cell`, `RefCell`.

use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>, // weak: must not keep the parent alive
    children: RefCell<Vec<Rc<Node>>>,
    visits: Cell<u32>, // `Copy` data needs no runtime borrow check
}

fn node(value: i32) -> Rc<Node> {
    Rc::new(Node {
        value,
        parent: RefCell::default(),
        children: RefCell::default(),
        visits: Cell::new(0),
    })
}

fn main() {
    let leaf = node(3);
    {
        let root = node(1);
        root.children.borrow_mut().push(Rc::clone(&leaf));
        *leaf.parent.borrow_mut() = Rc::downgrade(&root);
        leaf.visits.set(leaf.visits.get() + 1);

        println!(
            "root: strong={} weak={}",
            Rc::strong_count(&root),
            Rc::weak_count(&root)
        );
        let parent = leaf.parent.borrow().upgrade();
        println!("parent = {:?}", parent.map(|p| p.value));
    } // root is dropped here

    let parent = leaf.parent.borrow().upgrade();
    println!("parent after drop = {:?}", parent.map(|p| p.value));
    println!(
        "leaf = {}, visits = {}, children = {}",
        leaf.value,
        leaf.visits.get(),
        leaf.children.borrow().len()
    );

    // `RefCell` enforces the borrow rules at run time
    let cell = RefCell::new(0);
    let _first = cell.borrow_mut();
    println!("second borrow_mut ok? {}", cell.try_borrow_mut().is_ok());
}
