// An extra binary target in the same crate as the library — Cargo
// auto-discovers anything under src/bin/ as its own [[bin]] target, no
// Cargo.toml entry needed. Analogous to one CMakeLists.txt calling both
// add_library() and add_executable(), with the executable linking the
// library.

fn main() {
    println!("{}", ch02_build_and_packaging::utils::features::greeting());
    let widget = ch02_build_and_packaging::utils::visibility::Widget::new("cli-widget");
    println!("Widget label: {}", widget.label);
}
