//! Gives the program its icon and the version information that Explorer shows.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    winresource::WindowsResource::new()
        .set_icon("assets/icon.ico")
        // Task Manager shows this as the name
        .set("FileDescription", "WinMonitorWidget")
        .set("LegalCopyright", "MIT License")
        .compile()
        .expect("cannot embed the icon and the version information");
}
