use std::{env, path::PathBuf, process::Command};

fn find_rc() -> Option<PathBuf> {
    if let Ok(p) = env::var("RC") {
        let p = PathBuf::from(p);
        if p.is_file() { return Some(p); }
    }
    if let Ok(path) = env::var("PATH") {
        for dir in env::split_paths(&path) {
            let c = dir.join("rc.exe");
            if c.is_file() { return Some(c); }
        }
    }
    let root = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut versions: Vec<PathBuf> = std::fs::read_dir(&root).ok()?
        .filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.join("x64").join("rc.exe").is_file())
        .collect();
    versions.sort();
    versions.pop().map(|d| d.join("x64").join("rc.exe"))
}

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let Some(rc) = find_rc() else {
        println!("cargo:warning=rc.exe not found, the exe keeps the default icon");
        return;
    };
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("icon.res");
    let src = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets").join("icon.ico");
    let script = out.with_extension("rc");
    // rc.exe parses backslashes in quoted strings as escapes.
    let src_escaped = src.display().to_string().replace('\\', "\\\\");
    let _ = std::fs::write(&script, format!("1 ICON \"{}\"\n", src_escaped));
    let status = Command::new(rc).arg("/nologo").arg(format!("/fo{}", out.display())).arg(&script).status();
    match status {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg={}", out.display()),
        _ => println!("cargo:warning=could not compile the icon resource"),
    }
}
