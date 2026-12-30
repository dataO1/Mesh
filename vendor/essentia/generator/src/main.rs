//! Asks the installed Essentia which algorithms it has and writes the Rust
//! code for them to the given folder

fn main() -> std::io::Result<()> {
    let folder = std::env::args_os().nth(1).expect("folder for the code");
    essentia_codegen::generate_code(folder.as_ref())
}
