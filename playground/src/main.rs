// Scratch space — write and run whatever you're experimenting with here.
// This crate is intentionally NOT a workspace member (see Cargo.toml), so
// it's never built or tested by verify.sh.

fn main() {
    let words = vec!["ferris", "loves", "rust"];
    let shouted: Vec<String> = words.iter().map(|w| w.to_uppercase()).collect();
    println!("Playground is alive! {}", shouted.join(" "));
}
