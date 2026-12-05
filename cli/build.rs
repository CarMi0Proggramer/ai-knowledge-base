fn main() {
    println!("cargo:rerun-if-changed=../knowledge");
    println!("cargo:rerun-if-changed=../skills");
}
