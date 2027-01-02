use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("wasm32") {
        let out =
            std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo provides OUT_DIR"));
        std::fs::write(
            out.join("test_host.rs"),
            format!(
                "wasmtime::component::bindgen!({{inline: {:?}, world: \"components\"}});",
                satz_wit::PLUGIN_WIT,
            ),
        )
        .expect("write native test bindings");
    }
    // A JS string keeps the licence in the published script after minification.
    let package: serde_json::Value = serde_json::from_str(include_str!(
        "node_modules/@highlightjs/cdn-assets/package.json"
    ))?;
    let version = package["version"]
        .as_str()
        .ok_or("missing upstream version")?;
    let license = include_str!("node_modules/@highlightjs/cdn-assets/LICENSE");
    let notice = serde_json::to_string(&format!("@highlightjs/cdn-assets {version}\n\n{license}"))?;
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    fs::write(
        out.join("notice.js"),
        format!("window.satzHighlightjsNotice = {notice};\n"),
    )?;

    satz_wit::build::Plugin::builder(env!("CARGO_PKG_NAME"))
        .components()
        .build()
}
