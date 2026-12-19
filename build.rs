#[path = "resources/locales.rs"]
mod locales;
#[cfg(windows)]
#[path = "resources/windows.rs"]
mod resources;
fn main() {
    locales::generate();
    #[cfg(windows)]
    shaders();
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        #[cfg(windows)]
        {
            resources::embed(
                "glifo",
                "GL1F0-Studio.exe",
                "GL1F0 Studio - ASCII wallpapers",
            );
            #[cfg(feature = "mcp")]
            resources::embed("glifo-mcp", "glifo-mcp.exe", "GL1F0 Studio - MCP server");
        }
        println!("cargo:rerun-if-changed=glifo.manifest");
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:glifo.manifest");
    }
}

#[cfg(windows)]
fn shaders() {
    use windows::{Win32::Graphics::Direct3D::Fxc::D3DCompile, core::s};
    println!("cargo:rerun-if-changed=src/desktop/grid.hlsl");
    let source = include_bytes!("src/desktop/grid.hlsl");
    for (name, entry, target) in [
        ("grid.vs", s!("vertex"), s!("vs_5_0")),
        ("grid.ps", s!("pixel"), s!("ps_5_0")),
    ] {
        let (mut shader, mut errors) = (None, None);
        // The compiler only borrows source for the duration of this call.
        unsafe {
            if let Err(err) = D3DCompile(
                source.as_ptr().cast(),
                source.len(),
                None,
                None,
                None,
                entry,
                target,
                0,
                0,
                &mut shader,
                Some(&mut errors),
            ) {
                if let Some(log) = errors {
                    let text = std::slice::from_raw_parts(
                        log.GetBufferPointer().cast(),
                        log.GetBufferSize(),
                    );
                    panic!("{name}: {}", String::from_utf8_lossy(text));
                }
                panic!("{name}: {err}");
            }
            let blob = shader.unwrap();
            let bytes = std::slice::from_raw_parts(
                blob.GetBufferPointer().cast::<u8>(),
                blob.GetBufferSize(),
            );
            std::fs::write(
                std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join(name),
                bytes,
            )
            .unwrap();
        }
    }
}
