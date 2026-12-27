#[path = "src/art.rs"]
mod art;
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{env, fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    for path in ["art", "src/art.rs", "src/obs.html"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo build directory"));
    let mut pngs = Vec::new();
    let mut manifest = String::from("&[");
    for (i, pixmap) in art::sprites().into_iter().enumerate() {
        let png = pixmap.encode_png()?;
        fs::write(out.join(format!("{i}.png")), &png)?;
        pngs.push(STANDARD.encode(png));
        manifest.push_str(&format!("include_bytes!(\"{i}.png\") as &[u8],"));
    }
    manifest.push(']');
    fs::write(out.join("sprites.rs"), manifest)?;
    fs::write(
        out.join("obs.html"),
        include_str!("src/obs.html").replace("SPRITES", &serde_json::to_string(&pngs)?),
    )?;
    Ok(())
}
