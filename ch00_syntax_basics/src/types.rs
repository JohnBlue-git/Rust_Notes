//! `enum`, `struct` + `impl`, and `mod` — the `enum`/`class`/`namespace`
//! equivalents.
//!
//! Rust's `enum` is a tagged union: each variant can carry its own data,
//! unlike a plain C++ `enum`. A `struct` plus its `impl` block is the
//! closest thing to a C++ `class` — but Rust has no inheritance. Shared
//! behavior across unrelated types is expressed with a trait instead of a
//! base class, and a type "has" behavior by implementing the trait rather
//! than inheriting it.

/// A tagged-union enum: each variant carries the data specific to it.
pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
}

impl Shape {
    pub fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rectangle { width, height } => width * height,
        }
    }
}

/// `mod` groups related items under a path, like a C++ `namespace` — here
/// nested inside this file to keep the example self-contained.
pub mod inventory {
    pub struct Item {
        pub name: String,
        pub quantity: u32,
    }

    impl Item {
        pub fn new(name: &str, quantity: u32) -> Self {
            Item {
                name: name.to_string(),
                quantity,
            }
        }
    }
}

/// No base class — shared behavior is a trait, implemented independently
/// by unrelated structs (composition over inheritance).
pub trait Describe {
    fn describe(&self) -> String;
}

pub struct Circle {
    pub radius: f64,
}

pub struct Square {
    pub side: f64,
}

impl Describe for Circle {
    fn describe(&self) -> String {
        format!("circle with radius {}", self.radius)
    }
}

impl Describe for Square {
    fn describe(&self) -> String {
        format!("square with side {}", self.side)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_variants_carry_their_own_data() {
        let circle = Shape::Circle { radius: 2.0 };
        let rectangle = Shape::Rectangle {
            width: 3.0,
            height: 4.0,
        };
        assert!((circle.area() - std::f64::consts::PI * 4.0).abs() < 1e-9);
        assert_eq!(rectangle.area(), 12.0);
    }

    #[test]
    fn mod_groups_related_items() {
        let item = inventory::Item::new("bolt", 100);
        assert_eq!(item.name, "bolt");
        assert_eq!(item.quantity, 100);
    }

    #[test]
    fn unrelated_types_share_behavior_via_trait_not_inheritance() {
        let shapes: Vec<Box<dyn Describe>> = vec![
            Box::new(Circle { radius: 1.0 }),
            Box::new(Square { side: 2.0 }),
        ];
        let descriptions: Vec<String> = shapes.iter().map(|s| s.describe()).collect();
        assert_eq!(
            descriptions,
            vec!["circle with radius 1", "square with side 2"]
        );
    }
}
