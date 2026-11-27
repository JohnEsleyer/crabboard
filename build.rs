use std::env;

fn main() {
    let sketch_source = env::var("SKETCH_PATH").unwrap_or_else(|_| "sketch.cpp".to_string());

    cc::Build::new()
        .cpp(true)
        .file(&sketch_source)
        .include("include")
        .compile("sketch");

    println!("cargo:rerun-if-changed={}", sketch_source);
    println!("cargo:rerun-if-changed=include/Arduino.h");
    println!("cargo:rerun-if-env-changed=SKETCH_PATH");
}
