fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("assets/icon/icon.ico")
            .set("ProductName", "SpinTech")
            .set("FileDescription", "SpinTech")
            .set("CompanyName", "Matthan Motorsport Supply")
            .set("LegalCopyright", "Matthan Motorsport Supply");
        r.compile().expect("windows resources");
    }
}
