fn main() {
    slint_build::compile_with_config("ui.slint", Default::default()).expect("Slint build failed");
}
