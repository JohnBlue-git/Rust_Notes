use std::env;
use std::path::PathBuf;

fn main() {
    // C: compile c/mathlib.c into a static library and link it in — the
    // `add_library(mathlib STATIC ...)` + `target_link_libraries` step.
    cc::Build::new().file("c/mathlib.c").compile("mathlib");

    // C: generate the Rust declarations from the header instead of
    // hand-transcribing them (see src/c_bindgen.rs). The allowlist keeps
    // out everything the standard headers drag in; types the functions use
    // (mathlib_point) come along automatically.
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("Cargo always sets OUT_DIR"));
    bindgen::Builder::default()
        .header("c/mathlib.h")
        .allowlist_function("mathlib_.*")
        .generate()
        .expect("bindgen failed to parse c/mathlib.h")
        .write_to_file(out_dir.join("mathlib_bindings.rs"))
        .expect("failed to write bindgen output");

    // C++: cxx generates both halves of the bridge declared in
    // src/cpp_bridge.rs and compiles them together with the class itself.
    cxx_build::bridge("src/cpp_bridge.rs")
        .file("cpp/account.cpp")
        .std("c++17")
        .compile("account");

    // cxx_build already reruns on changes to src/cpp_bridge.rs itself.
    for path in ["c/mathlib.h", "c/mathlib.c", "cpp/account.h", "cpp/account.cpp"] {
        println!("cargo:rerun-if-changed={path}");
    }
}
