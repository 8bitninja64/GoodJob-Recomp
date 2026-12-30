// The program's icon and version details, when tools/build_program.py has made them (Windows).
fn main() {
    println!("cargo:rerun-if-env-changed=GOODJOB_RESOURCES");
    if let Ok(file) = std::env::var("GOODJOB_RESOURCES") {
        println!("cargo:rerun-if-changed={file}");
        println!("cargo:rustc-link-arg-bins={file}");
    }
}
