//! Enforces the graphics backend boundary: the platform-neutral half of
//! `engine::gfx` (scene, frame preparation, the backend trait, the front-end)
//! never names a platform API. Only `src/gfx/metal/**` may touch Metal/objc2.

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries {
        let path = entry.expect("readable directory entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).to_string_lossy().replace('\\', "/")
}

const PLATFORM_TOKENS: [&str; 9] = [
    "objc2",
    "MTL",
    "CAMetalLayer",
    "NSString",
    "NSError",
    "winit",
    "CoreGraphics",
    "CoreAudio",
    "raw_window_handle",
];

/// Check the code of a source file, ignoring its line comments: a neutral file
/// may document where the platform backend lives, but must never use it.
fn assert_neutral(src: &str, name: &str, tokens: &[&str]) {
    let code: String = src.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
    for tok in tokens {
        assert!(!code.contains(tok), "{name} uses {tok} in code: platform code belongs under src/gfx/metal/ only");
    }
}

#[test]
fn neutral_gfx_sources_name_no_platform_api() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/gfx");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    assert!(!files.is_empty(), "gfx sources exist");
    let mut saw_metal = false;
    for f in &files {
        let name = rel(&root, f);
        let src = fs::read_to_string(f).expect("read gfx source");
        if name.starts_with("metal/") {
            saw_metal = true;
            continue;
        }
        assert_neutral(&src, &name, &PLATFORM_TOKENS);
        if name != "mod.rs" {
            // scene.rs, frame.rs and backend.rs must not reference the Metal backend at all;
            // mod.rs is allowed only the platform-selection hook in default_backend().
            assert_neutral(&src, &name, &["MetalBackend", "metal::", "gfx::metal"]);
        }
    }
    assert!(saw_metal, "the macOS Metal backend lives under src/gfx/metal/");
    assert!(root.join("metal/mod.rs").exists() && root.join("metal/shaders/common.metal").exists());
    let lib = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs")).expect("lib.rs");
    assert!(lib.contains("pub mod gfx;"), "the gfx layer is exposed from the engine crate");
}

#[test]
fn the_demo_app_is_backend_neutral() {
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lab/engine-demo/src");
    let mut files = Vec::new();
    rust_files(&demo, &mut files);
    for f in &files {
        let src = fs::read_to_string(f).expect("read demo source");
        let name = f.to_string_lossy().to_string();
        assert_neutral(&src, &name, &["objc2", "MTL", "CAMetalLayer", "winit", "CoreGraphics", "CoreAudio", "raw_window_handle"]);
    }
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lab/engine-demo/Cargo.toml");
    if manifest.exists() {
        let toml = fs::read_to_string(&manifest).expect("read demo manifest");
        let deps = toml.split("[dependencies]").nth(1).unwrap_or("");
        assert!(!deps.contains("objc2"), "the demo app depends on engine's neutral gfx API, never on objc2 directly");
    }
}
