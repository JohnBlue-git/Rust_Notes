// The "executable" side of this workspace — this crate's own Cargo.toml
// (the workspace root) links against the `engine` subdirectory via a path
// dependency, the same relationship a CMake target_link_libraries(app
// PRIVATE engine) sets up between a top-level project and a subdirectory
// library.

fn main() {
    println!("{}", engine::greet("world"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn app_can_call_into_the_engine_subproject() {
        assert_eq!(engine::greet("world"), "Hello from engine, world!");
    }
}
