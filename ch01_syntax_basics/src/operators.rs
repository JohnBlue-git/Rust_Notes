//! Operators, including operator overloading via traits.
//!
//! Arithmetic (`+ - * / %`), comparison (`== != < > <= >=`), logical
//! (`&& || !`), and bitwise (`& | ^ << >>`) operators all exist in Rust
//! with the same spelling as C++. Overloading one on your own type means
//! implementing the matching trait from `std::ops` (or `std::cmp`) instead
//! of writing `operator+`.

use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Equivalent to overloading `operator+` for a C++ struct.
impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overloaded_add_combines_points() {
        let a = Point { x: 1, y: 2 };
        let b = Point { x: 3, y: 4 };
        assert_eq!(a + b, Point { x: 4, y: 6 });
    }

    #[test]
    fn bitwise_and_logical_operators_match_cpp() {
        assert_eq!(0b1010 & 0b0110, 0b0010);
        assert_eq!(0b1010 | 0b0110, 0b1110);
        assert!(true && !false);
    }
}
