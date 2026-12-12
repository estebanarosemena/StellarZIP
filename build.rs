fn main() {
    slint_build::compile_with_config(
        "ui/app.slint",
        slint_build::CompilerConfiguration::new().with_style("fluent-dark".into()),
    )
    .unwrap();

    // the program's icon and version information, as Windows shows them in Explorer and the task bar
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon/stellarzip.ico");
        res.set("ProductName", "StellarZIP");
        res.set("FileDescription", "StellarZIP, a free archive manager");
        res.set("CompanyName", "Esteban Arosemena");
        res.set("LegalCopyright", "Free software under the GNU GPLv3");
        res.compile().expect("could not embed the icon");
    }
}
