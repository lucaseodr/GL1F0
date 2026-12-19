use std::{env, fs, path::PathBuf, process::Command};

#[path = "../src/brand.rs"]
mod brand;

fn icon() -> Vec<u8> {
    // ICONDIR followed by 32-bit bottom-up DIBs with an AND mask.
    let mut bytes = vec![0, 0, 1, 0, 3, 0];
    let mut images = Vec::new();
    for size in [16usize, 32, 48] {
        let mask = (size.div_ceil(32) * 4) * size;
        let length = 40 + size * size * 4 + mask;
        bytes.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        bytes.extend((length as u32).to_le_bytes());
        bytes.extend(((54 + images.len()) as u32).to_le_bytes());
        for field in [40, size as u32, 2 * size as u32, 0x200001, 0, 0, 0, 0, 0, 0] {
            images.extend(field.to_le_bytes());
        }
        let unit = size / 11;
        let border = (size - unit * 9) / 2;
        for y in (0..size).rev() {
            for x in 0..size {
                let inside = (border..border + unit * 9).contains(&x)
                    && (border..border + unit * 9).contains(&y);
                let sun =
                    inside && brand::LOGO[(y - border) / unit] & (1 << ((x - border) / unit)) != 0;
                images.extend(if sun {
                    [0x55, 0x89, 0xff, 0xff]
                } else {
                    [0x1b, 0x17, 0x17, 0xff]
                });
            }
        }
        images.resize(images.len() + mask, 0);
    }
    bytes.extend(images);
    bytes
}

fn compiler() -> PathBuf {
    if let Some(rc) = env::var_os("RC") {
        return rc.into();
    }
    let root = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join("Windows Kits/10/bin");
    root.read_dir()
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join("x64/rc.exe"))
        .filter(|p| p.is_file())
        .max()
        .unwrap_or_else(|| "rc.exe".into())
}

pub fn embed(bin: &str, filename: &str, description: &str) {
    println!("cargo:rerun-if-changed={}", file!());
    println!(
        "cargo:rerun-if-changed={}",
        std::path::Path::new(file!())
            .parent()
            .unwrap()
            .join("../src/brand.rs")
            .display()
    );
    println!("cargo:rerun-if-env-changed=RC");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("studio.ico"), icon()).unwrap();
    let ver = env!("CARGO_PKG_VERSION");
    let numbers = format!(
        "{},{},{},0",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH")
    );
    let rc = format!(
        r#"1 ICON "studio.ico"
1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
FILEOS 0x40004
FILETYPE 1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "041604b0"
    BEGIN
      VALUE "FileDescription", "{description}\0"
      VALUE "FileVersion", "{ver}\0"
      VALUE "ProductVersion", "{ver}\0"
      VALUE "ProductName", "GL1F0 Studio\0"
      VALUE "OriginalFilename", "{filename}\0"
      VALUE "CompanyName", "Lucas Reis - lucaseodr\0"
      VALUE "LegalCopyright", "Copyright (C) 2026 Lucas Reis - lucaseodr\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0416, 1200
  END
END
"#
    );
    let res = format!("{bin}.res");
    fs::write(out.join("studio.rc"), rc).unwrap();
    let status = Command::new(compiler())
        .current_dir(&out)
        .args(["/nologo", "/fo", &res, "studio.rc"])
        .status()
        .expect("Windows SDK rc.exe required");
    assert!(status.success(), "failed to embed Windows resources");
    println!("cargo:rustc-link-arg-bin={bin}={}", out.join(res).display());
}
