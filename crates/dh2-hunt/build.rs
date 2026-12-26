//! Gives the program its icon and what Windows shows under Properties.

fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|t| t == "windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("icon.ico").set("ProductName", "Deer Hunter II HD").set("FileDescription", "Deer Hunter II HD").set("OriginalFilename", "Deer Hunter II.exe").set("LegalCopyright", "See Credits and licences.txt");
        r.compile().expect("the icon can't be added");
    }
}
