use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let icons_dir = manifest_dir.join("icons");
    
    // Tell cargo to rerun if icons change
    println!("cargo:rerun-if-changed=icons/icon16.png");
    println!("cargo:rerun-if-changed=icons/icon32.png");
    println!("cargo:rerun-if-changed=icons/icon64.png");
    println!("cargo:rerun-if-changed=icons/icon.ico");
    
    // Try to generate icon.ico if it doesn't exist
    let ico_path = icons_dir.join("icon.ico");
    if !ico_path.exists() {
        if let Err(e) = generate_ico(&icons_dir, &ico_path) {
            eprintln!("Warning: Failed to generate icon.ico: {}", e);
        }
    }
    
    // Set the icon path for tauri-build
    println!("cargo:rustc-env=TAURI_ICON_PATH={}", ico_path.display());
    
    // Fix TaskDialogIndirect: embed Common Controls v6 manifest
    // Tauri's window stack (tao/wry) imports TaskDialogIndirect which only
    // exists in comctl32 v6. Without this manifest, Windows loader binds
    // comctl32 v5 and the process dies with STATUS_ENTRYPOINT_NOT_FOUND.
    let windows_msvc = env::var("CARGO_CFG_TARGET_OS").as_deref() == Some("windows")
        && env::var("CARGO_CFG_TARGET_ENV").as_deref() == Some("msvc");
    if windows_msvc {
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg=/MANIFESTDEPENDENCY:type='win32' name='Microsoft.Windows.Common-Controls' version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'"
        );
    }
}

fn generate_ico(icons_dir: &PathBuf, ico_path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    use std::fs::File;
    use std::io::{BufWriter, Write};
    
    let png16 = std::fs::read(icons_dir.join("icon16.png"))?;
    let png32 = std::fs::read(icons_dir.join("icon32.png"))?;
    let png64 = std::fs::read(icons_dir.join("icon64.png"))?;
    
    let images = vec![
        (16, 16, &png16),
        (32, 32, &png32),
        (64, 64, &png64),
    ];
    
    let mut file = BufWriter::new(File::create(ico_path)?);
    
    file.write_all(&[0, 0, 1, 0, images.len() as u8, 0])?;
    
    let mut offset = 6 + 16 * images.len() as u32;
    let mut entries = Vec::new();
    
    for (w, h, data) in &images {
        let w_byte = if *w >= 256 { 0 } else { *w as u8 };
        let h_byte = if *h >= 256 { 0 } else { *h as u8 };
        
        entries.push((
            w_byte, h_byte, 0u8, 0u8, 1u16, 0u16, 32u16, data.len() as u32, offset
        ));
        offset += data.len() as u32;
    }
    
    for (w, h, _, _, planes, _, bit_count, size, off) in &entries {
        file.write_all(&[*w, *h, 0, 0])?;
        file.write_all(&planes.to_le_bytes())?;
        file.write_all(&bit_count.to_le_bytes())?;
        file.write_all(&size.to_le_bytes())?;
        file.write_all(&off.to_le_bytes())?;
    }
    
    for (_, _, data) in &images {
        file.write_all(data)?;
    }
    
    file.flush()?;
    println!("Generated icon.ico at {}", ico_path.display());
    
    Ok(())
}
