mod display; // This imports the display file into our project, and allows us to use the components in it with "display::"
const W_TITLE: &str = "Rust: Simple Render"; // Constant variable we'll use to set the window title.
fn main() {
    display::init_display(W_TITLE); // Starts the display module from within the module.
}