fn main() {
    #[cfg(target_os = "windows")]
    {
        // Inject VC-LTL5 & YY-Thunks for Windows 7 SP1 32-bit/64-bit compatibility
        // so the resulting binary needs no external VC++ Redistributable or Win8/10+ DLLs.
        oldwin::overwrite_subsystem(oldwin::Subsystem::Windows);
        oldwin::inject();
        println!("cargo:rerun-if-changed=build.rs");
    }
}
