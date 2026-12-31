//! Puts the icon in the .exe, for the taskbar, shortcuts and Explorer.

fn main() {
    println!("cargo:rerun-if-changed=assets/dibs.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/dibs.ico").set("ProductName", "dibs").set("FileDescription", "dibs");
        res.compile().expect("could not add the icon");
    }
}
