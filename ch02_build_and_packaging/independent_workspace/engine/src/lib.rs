// The "library subproject" — analogous to a CMake add_library() target
// inside a subdirectory of a larger project.

pub fn greet(name: &str) -> String {
    format!("Hello from engine, {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_includes_the_name() {
        assert_eq!(greet("world"), "Hello from engine, world!");
    }
}
