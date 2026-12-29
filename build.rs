//! Gives `idlewalker.exe` its icon and version details. Other systems take theirs from
//! elsewhere (the macOS app bundle, the window icon on Linux), so nothing happens for them.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/IdleWalker.ico");
    // The system being built for, which is not always the one building.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    winresource::WindowsResource::new()
        .set_icon("assets/IdleWalker.ico")
        // Task Manager lists the program under its description.
        .set("FileDescription", "IdleWalker")
        .set("ProductName", "IdleWalker")
        .compile()
        .expect("a resource compiler (rc.exe of the Windows SDK, or windres) is needed to build idlewalker.exe");
}
