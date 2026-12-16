//! Embeds `NIGHTJAR_VERSION` from `client/app/build.gradle` for `nightjar-desktop-config`.

#[path = "src/version_name.rs"]
mod version_name;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CARGO_MANIFEST_DIR");
    // The release version is Android's versionName, so both clients report the same one.
    let manifest_dir = std::path::PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"),
    );
    let gradle = manifest_dir.join("../../app/build.gradle");
    println!("cargo:rerun-if-changed=../../app/build.gradle");
    println!("cargo:rerun-if-changed=src/version_name.rs");
    let gradle_text = std::fs::read_to_string(&gradle)
        .unwrap_or_else(|e| panic!("read {}: {e}", gradle.display()));
    let version = version_name::parse(&gradle_text)
        .unwrap_or_else(|| panic!("no versionName \"<version>\" line in {}", gradle.display()));
    println!("cargo:rustc-env=NIGHTJAR_VERSION={version}");

    // Language tables, gzip-compressed into OUT_DIR for strings.rs to embed with
    // include_bytes!: 3.08 MB of JSONL becomes 0.96 MB in the binary, and only the
    // language in use is decompressed, once.
    use std::io::Write;
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"))
        .join("strings");
    std::fs::create_dir_all(&out).expect("create OUT_DIR/strings");
    let tables = manifest_dir.join("src/strings");
    for entry in std::fs::read_dir(&tables).expect("read src/strings") {
        let path = entry.expect("strings entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("jsonl") {
            continue;
        }
        println!("cargo:rerun-if-changed={}", path.display());
        let raw = std::fs::read(&path).expect("read language table");
        let name = path.file_name().expect("table name").to_string_lossy();
        let file = std::fs::File::create(out.join(format!("{name}.gz")))
            .expect("create compressed table");
        let mut encoder =
            flate2::write::GzEncoder::new(file, flate2::Compression::best());
        encoder.write_all(&raw).expect("compress language table");
        encoder.finish().expect("finish compressed table");
    }
}
