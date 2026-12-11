use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn build_metadata(output: &Path) {
    fn collect(path: &Path, files: &mut Vec<PathBuf>) {
        if path.is_file() {
            files.push(path.into());
        } else if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_symlink() {
                    collect(&path, files);
                }
            }
        }
    }
    let mut files = Vec::new();
    for path in [
        "src",
        "tests",
        "examples",
        "benches",
        "scripts",
        "addons",
        "assets",
        "build.rs",
        "Cargo.toml",
        "Cargo.lock",
        "validation/protected-datasets-v7.3.json",
    ] {
        println!("cargo:rerun-if-changed={path}");
        collect(Path::new(path), &mut files);
    }
    files.sort();
    let profile = env::var("PROFILE").unwrap_or_default();
    let target = env::var("TARGET").unwrap_or_default();
    let test_sources = env::var_os("CARGO_FEATURE_TEST_SOURCES").is_some();
    let mut hash = 0xcbf29ce484222325u64;
    for bytes in files
        .iter()
        .flat_map(|p| {
            [
                p.to_string_lossy().as_bytes().to_vec(),
                fs::read(p).expect("build input readable"),
            ]
        })
        .chain([
            profile.as_bytes().to_vec(),
            target.as_bytes().to_vec(),
            vec![u8::from(test_sources)],
        ])
    {
        for byte in bytes {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
    }
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .output()
            .ok()
            .filter(|v| v.status.success())
            .and_then(|v| String::from_utf8(v.stdout).ok())
    };
    let revision = git(&["rev-parse", "HEAD"]).map(|v| v.trim().to_owned());
    let dirty = git(&["status", "--porcelain=v1", "--untracked-files=normal"])
        .map(|v| !v.trim().is_empty());
    println!("cargo:rerun-if-changed=.git/HEAD");
    if let Some(path) = git(&["rev-parse", "--git-path", "HEAD"]) {
        println!("cargo:rerun-if-changed={}", path.trim());
    }
    if let Some(reference) = git(&["symbolic-ref", "-q", "HEAD"]) {
        if let Some(path) = git(&["rev-parse", "--git-path", reference.trim()]) {
            println!("cargo:rerun-if-changed={}", path.trim());
        }
    }
    let id = format!(
        "rie-{}-{}-{hash:016x}-{profile}",
        revision
            .as_deref()
            .map(|s| &s[..s.len().min(12)])
            .unwrap_or("nogit"),
        env::var("CARGO_PKG_VERSION").unwrap()
    );
    fs::write(output.join("runtime_build.rs"),format!("pub const BUILD_ID: &str = {id:?};\npub const GIT_REVISION: Option<&str> = {revision:?};\npub const DIRTY: Option<bool> = {dirty:?};\npub const CONFIGURATION: &str = {profile:?};\npub const TARGET: &str = {target:?};\npub const TEST_SOURCES: bool = {test_sources};\n")).expect("build metadata writable");
}

fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    build_metadata(&output);
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/app.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let gnu = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu");
    let resource = output.join("app.res");
    let mut compiler = Command::new(if gnu { "llvm-rc" } else { "rc" });
    if gnu {
        compiler.arg("/no-preprocess");
    } else {
        compiler.arg("/nologo");
    }
    let status = compiler
        .arg("/fo")
        .arg(&resource)
        .arg("assets/app.rc")
        .status()
        .expect("Windows resource compiler missing; use scripts/Build.ps1 -Bootstrap");
    assert!(status.success(), "Windows icon resource compilation failed");
    let linked = if gnu {
        let object = output.join("app.o");
        let machine = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
            "x86_64" => "/machine:x64",
            "x86" => "/machine:x86",
            "aarch64" => "/machine:arm64",
            _ => panic!("Unsupported Windows resource architecture"),
        };
        let status = Command::new("llvm-cvtres")
            .args([machine, "/timestamp:0"])
            .arg(format!("/out:{}", object.display()))
            .arg(&resource)
            .status()
            .expect("llvm-cvtres missing; use scripts/Build.ps1 -Bootstrap");
        assert!(status.success(), "Windows icon resource conversion failed");
        object
    } else {
        resource
    };
    println!("cargo:rustc-link-arg={}", linked.display());
}
