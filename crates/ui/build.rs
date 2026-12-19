//! Build the small native window-placement bridge for AppKit menus.
fn main() {
    println!("cargo:rerun-if-changed=src/mac_popup.m");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        cc::Build::new()
            .file("src/mac_popup.m")
            .flag("-fobjc-arc")
            .compile("folio_popup");
        println!("cargo:rustc-link-lib=framework=AppKit");
    }
}
