//! Windows only: icon and version of the program file.
//! Needs windres. Without it the program builds, with the default icon of Windows.

#[path = "src/icon.rs"]
mod icon;

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    for file in ["build.rs", "src/icon.rs"] {
        println!("cargo:rerun-if-changed={file}");
    }
    println!("cargo:rerun-if-env-changed=WINDRES");
    // The system built for, not the one that builds.
    let target = |key: &str| std::env::var(format!("CARGO_CFG_TARGET_{key}")).unwrap_or_default();
    if target("OS") != "windows" || target("ENV") != "gnu" {
        return;
    }
    let dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("set by cargo"));
    match resource(&dir, &target("ARCH")) {
        Ok(object) => println!("cargo:rustc-link-arg-bins={}", object.display()),
        Err(reason) => println!("cargo:warning=no icon in the program file: {reason}"),
    }
}

fn resource(dir: &Path, arch: &str) -> Result<PathBuf, String> {
    let write = |name: &str, bytes: &[u8]| {
        std::fs::write(dir.join(name), bytes).map_err(|e| format!("{name}: {e}"))
    };
    write("foldout.ico", &ico(&[16, 20, 24, 32, 48, 64, 256]))?;
    write("foldout.rc", script().as_bytes())?;
    let prefixed = format!("{arch}-w64-mingw32-windres");
    let chosen = std::env::var("WINDRES").ok();
    let mut reason = String::new();
    for tool in chosen
        .iter()
        .map(String::as_str)
        .chain([&*prefixed, "windres"])
    {
        let run = Command::new(tool)
            .current_dir(dir)
            .args(["foldout.rc", "-O", "coff", "-o", "foldout-res.o"])
            .output();
        match run {
            Ok(done) if done.status.success() => return Ok(dir.join("foldout-res.o")),
            Ok(done) => reason = String::from_utf8_lossy(&done.stderr).trim().to_owned(),
            Err(e) if reason.is_empty() => reason = format!("{tool}: {e}"),
            Err(_) => {}
        }
    }
    Err(reason.replace('\n', " "))
}

fn script() -> String {
    let version = env!("CARGO_PKG_VERSION");
    let numbers = version.split(['.', '-']).take(3).collect::<Vec<_>>();
    let numbers = format!("{},0", numbers.join(","));
    let licence = env!("CARGO_PKG_LICENSE");
    format!(
        r#"1 ICON "foldout.ico"
1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "FileDescription", "foldout"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "foldout-viewer"
      VALUE "LegalCopyright", "Licence {licence}"
      VALUE "OriginalFilename", "foldout-viewer.exe"
      VALUE "ProductName", "foldout"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 0x04B0
  END
END
"#
    )
}

/// ICO file: one 32-bit bitmap per size, bottom row first, BGRA.
fn ico(sizes: &[u32]) -> Vec<u8> {
    let mut head: Vec<u8> = Vec::new();
    let mut body: Vec<u8> = Vec::new();
    for value in [0u16, 1, sizes.len() as u16] {
        head.extend(value.to_le_bytes());
    }
    for &size in sizes {
        // One bit per pixel, rows on 4 bytes. Unused when there is an alpha channel.
        let mask = (size.div_ceil(32) * 4 * size) as usize;
        let start = body.len();
        for value in [40, size, 2 * size, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            body.extend(value.to_le_bytes());
        }
        let pixels = icon::rgba(size);
        for row in pixels.chunks_exact(size as usize * 4).rev() {
            for pixel in row.as_chunks::<4>().0 {
                body.extend([pixel[2], pixel[1], pixel[0], pixel[3]]);
            }
        }
        body.resize(body.len() + mask, 0);
        // 256 is written 0.
        head.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        head.extend(((body.len() - start) as u32).to_le_bytes());
        head.extend(((6 + 16 * sizes.len() + start) as u32).to_le_bytes());
    }
    head.extend(body);
    head
}
