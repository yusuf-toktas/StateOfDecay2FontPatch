// Windows: version information in the exe (product, publisher, copyright; the version comes
// from Cargo.toml). Code signing checks these fields, and they tell users what the file is.
fn main() {
    #[cfg(windows)]
    {
        let mut r = winresource::WindowsResource::new();
        r.set("ProductName", "SoD2 Font Patch")
            .set("FileDescription", "SoD2 Font Patch")
            .set("CompanyName", "Yusuf Toktaş")
            .set("LegalCopyright", "Copyright © 2026 Yusuf Toktaş. Apache License 2.0.")
            .set("OriginalFilename", "sod2-font-patch.exe");
        r.compile().expect("Windows version resource");
    }
}
