//! OOP-style design with structs, traits, and composition rather than classes.

pub trait Shape {
    fn area(&self) -> f64;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    pub radius: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

pub struct NamedShape {
    pub name: String,
    pub shape: Box<dyn Shape>,
}

impl Shape for NamedShape {
    fn area(&self) -> f64 {
        self.shape.area()
    }
}

pub fn areas(shapes: &[&dyn Shape]) -> Vec<f64> {
    shapes.iter().map(|shape| shape.area()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trait_objects_dispatch_to_each_concrete_shape() {
        let rectangle = Rectangle {
            width: 3.0,
            height: 4.0,
        };
        let circle = Circle { radius: 1.0 };
        let shapes: [&dyn Shape; 2] = [&rectangle, &circle];

        let got = areas(&shapes);
        assert_eq!(got[0], 12.0);
        assert!((got[1] - std::f64::consts::PI).abs() < 1e-12);
    }

    #[test]
    fn composition_delegates_to_the_contained_shape() {
        let named = NamedShape {
            name: "box".to_owned(),
            shape: Box::new(Rectangle {
                width: 2.0,
                height: 5.0,
            }),
        };

        assert_eq!(named.area(), 10.0);
    }
}
