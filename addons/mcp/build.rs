fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon.ico");
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("../../assets/icon.ico");
        r.set("ProductName", "CanvasStudio MCP").set("FileDescription", "CanvasStudio MCP add-on").set("CompanyName", "Lokashaka").set("LegalCopyright", "(c) 2026 Lokashaka. MIT + Commons Clause");
        if let Err(e) = r.compile() {
            println!("cargo:warning=The exe has no icon: {e}");
        }
    }
}
