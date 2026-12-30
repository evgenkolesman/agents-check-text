// The migrations are built into the program: rebuild it when a file there is added or changed.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
