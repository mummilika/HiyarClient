fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icons/icon.ico");

        let version = env!("CARGO_PKG_VERSION");
        res.set("CompanyName", "Hıyar Client");
        res.set("ProductName", "Hıyar Client");
        res.set("FileDescription", "Hıyar Client");
        res.set(
            "LegalCopyright",
            "GPL-3.0, based on OneLauncher © Polyfrost",
        );
        res.set("OriginalFilename", "oneclient_app.exe");
        res.set("InternalName", "oneclient_app");
        res.set("FileVersion", version);
        res.set("ProductVersion", version);

        res.compile()
            .expect("failed to embed Windows icon resource");
    }
}
