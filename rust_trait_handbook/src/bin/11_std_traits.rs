//! Ch11: The std traits you will implement most often
//!
//! Formatting : Display, Debug
//! Comparison : PartialEq, Eq, PartialOrd, Ord, Hash
//! Conversion : From/Into, TryFrom/TryInto, FromStr, AsRef
//! Operators  : Add, Mul, Neg, AddAssign, Index, IndexMut
//! Smart ptr  : Deref, DerefMut, Drop
//! Utility    : Default, Clone, Copy
#![allow(dead_code)]

use std::cmp::Ordering;
use std::collections::HashSet;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Add, AddAssign, Deref, Index, IndexMut, Mul, Neg};
use std::str::FromStr;

// ---------------------------------------------------------------------------
// 1. A value type: derive what is mechanical, implement the rest by hand
// ---------------------------------------------------------------------------
// Copy needs Clone. Eq needs PartialEq. Ord needs PartialOrd + Eq.
// f64 is only PartialEq/PartialOrd (NaN != NaN), so Vec2 cannot be Eq/Ord/Hash.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Vec2 {
    x: f64,
    y: f64,
}

// Display: user-facing text (Debug is the programmer-facing one).
impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// Operator overloading = implementing traits from std::ops.
impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + o.x,
            y: self.y + o.y,
        }
    }
}
impl AddAssign for Vec2 {
    fn add_assign(&mut self, o: Vec2) {
        self.x += o.x;
        self.y += o.y;
    }
}
impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        Vec2 {
            x: -self.x,
            y: -self.y,
        }
    }
}
// Different Rhs types are different impls.
impl Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f64) -> Vec2 {
        Vec2 {
            x: self.x * k,
            y: self.y * k,
        }
    }
}
// `2.0 * v` needs an impl on f64. Legal: Vec2 (local) is in the trait arguments.
impl Mul<Vec2> for f64 {
    type Output = Vec2;
    fn mul(self, v: Vec2) -> Vec2 {
        v * self
    }
}

// Conversions. Implement From, get Into for free (ch09).
impl From<(f64, f64)> for Vec2 {
    fn from((x, y): (f64, f64)) -> Vec2 {
        Vec2 { x, y }
    }
}

// FromStr powers `"1,2".parse::<Vec2>()`.
impl FromStr for Vec2 {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s.split_once(',').ok_or("expected 'x,y'")?;
        let x = x.trim().parse::<f64>().map_err(|e| e.to_string())?;
        let y = y.trim().parse::<f64>().map_err(|e| e.to_string())?;
        Ok(Vec2 { x, y })
    }
}

// TryFrom: conversion that can fail.
#[derive(Debug)]
struct Even(u32);
impl TryFrom<u32> for Even {
    type Error = String;
    fn try_from(v: u32) -> Result<Self, String> {
        if v.is_multiple_of(2) {
            Ok(Even(v))
        } else {
            Err(format!("{v} is odd"))
        }
    }
}

// ---------------------------------------------------------------------------
// 2. Ordering and hashing must agree with equality
// ---------------------------------------------------------------------------
// Contract: a == b  =>  hash(a) == hash(b)  and  a.cmp(b) == Equal.
// Here `label` is ignored by ALL FOUR impls, so they stay consistent.
#[derive(Debug)]
struct Version {
    major: u32,
    minor: u32,
    label: String,
}
impl PartialEq for Version {
    fn eq(&self, o: &Self) -> bool {
        (self.major, self.minor) == (o.major, o.minor)
    }
}
impl Eq for Version {} // marker trait: "== is a true equivalence relation"
impl PartialOrd for Version {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o)) // always delegate to Ord when you have a total order
    }
}
impl Ord for Version {
    fn cmp(&self, o: &Self) -> Ordering {
        self.major.cmp(&o.major).then(self.minor.cmp(&o.minor))
    }
}
impl Hash for Version {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.major.hash(h);
        self.minor.hash(h);
    }
}
fn v(major: u32, minor: u32, label: &str) -> Version {
    Version {
        major,
        minor,
        label: label.into(),
    }
}

// ---------------------------------------------------------------------------
// 3. Deref (smart-pointer style) and deref coercion
// ---------------------------------------------------------------------------
struct Name(String);
impl Deref for Name {
    type Target = String;
    fn deref(&self) -> &String {
        &self.0
    }
}
fn shout(s: &str) -> String {
    s.to_uppercase()
}
// shout(&name): &Name -> &String -> &str. The compiler chains Deref impls.

// ---------------------------------------------------------------------------
// 4. Drop: deterministic cleanup (RAII)
// ---------------------------------------------------------------------------
struct Guard(&'static str);
impl Drop for Guard {
    fn drop(&mut self) {
        println!("drop({})", self.0);
    }
}

// ---------------------------------------------------------------------------
// 5. Index / IndexMut with a custom index type
// ---------------------------------------------------------------------------
struct Grid {
    w: usize,
    cells: Vec<i32>,
}
impl Index<(usize, usize)> for Grid {
    type Output = i32;
    fn index(&self, (r, c): (usize, usize)) -> &i32 {
        &self.cells[r * self.w + c]
    }
}
impl IndexMut<(usize, usize)> for Grid {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut i32 {
        &mut self.cells[r * self.w + c]
    }
}

// ---------------------------------------------------------------------------
// 6. AsRef: accept "anything that can be viewed as X"
// ---------------------------------------------------------------------------
fn count_bytes<B: AsRef<[u8]>>(b: B) -> usize {
    b.as_ref().len()
}

fn main() {
    println!("--- Vec2 operators and conversions");
    let a = Vec2 { x: 1.0, y: 2.0 };
    let mut b: Vec2 = (3.0, 4.0).into();
    b += a;
    println!("{} {} {} {}", a + b, -a, a * 2.0, 0.5 * b);
    println!("{:?}", "7, 8".parse::<Vec2>());
    println!("{:?}", "oops".parse::<Vec2>());
    println!("{:?}", Vec2::default());

    println!("--- TryFrom");
    println!("{:?}", Even::try_from(4));
    let r: Result<Even, _> = 7u32.try_into();
    println!("{r:?}");

    println!("--- Ord / Eq / Hash");
    let mut versions = [v(1, 2, "b"), v(0, 9, "a"), v(1, 0, "c")];
    versions.sort();
    println!(
        "{:?}",
        versions
            .iter()
            .map(|x| (x.major, x.minor))
            .collect::<Vec<_>>()
    );
    println!("max = {:?}", versions.iter().max().map(|x| &x.label));
    let mut set = HashSet::new();
    set.insert(v(1, 0, "first"));
    println!("duplicate inserted? {}", set.insert(v(1, 0, "second"))); // false

    println!("--- Deref");
    let n = Name("alice".into());
    println!("{} (len {})", shout(&n), n.len());

    println!("--- Drop order (reverse of declaration)");
    {
        let _g1 = Guard("first");
        let g2 = Guard("second");
        let _g3 = Guard("third");
        drop(g2); // early, explicit
        println!("end of scope");
    }

    println!("--- Index");
    let mut g = Grid {
        w: 3,
        cells: vec![0; 6],
    };
    g[(1, 2)] = 9;
    println!("{}", g[(1, 2)]);

    println!("--- AsRef");
    println!(
        "{} {} {}",
        count_bytes("abc"),
        count_bytes(String::from("hello")),
        count_bytes(vec![1u8, 2])
    );
}
