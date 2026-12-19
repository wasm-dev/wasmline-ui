// rust-embed embeds `web/dist` at compile time in release builds. Cargo does not
// track files referenced by `#[folder]` on its own, so emit change markers for
// every built asset to force a rebuild (and re-embed) after `npm run build`.
use std::path::Path;

fn visit(dir: &Path) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            visit(&path);
        } else {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}

fn main() {
    let dist = Path::new("../../web/dist");
    if dist.exists() {
        visit(dist);
    }
}
