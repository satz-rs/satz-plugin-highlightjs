mod host;

use host::bindings::*;
use sha2::{Digest, Sha256};

#[test]
fn supplies_the_highlightjs_partial_with_local_styles_and_script_without_grants() {
    let (mut store, plugin) = host::load();
    let context = Context {
        settings: None,
        resources: None,
    };
    let bundle = plugin
        .call_supply_components(&mut store, &context)
        .expect("call supply-components")
        .expect("supply highlightjs without grants");

    let [partial] = bundle.templates.as_slice() else {
        panic!("expected one highlightjs template");
    };
    assert_eq!(partial.name, "components/highlightjs.html");
    assert!(partial.source.contains(r#"rel="stylesheet""#));
    assert!(partial.source.contains("<script"));
    assert!(
        !partial.source.contains("://"),
        "expected local assets only"
    );

    assert_eq!(bundle.assets.len(), 2);
    for (path, media_type, marker) in [
        (
            "components/highlightjs.css",
            "text/css",
            r#"data-satz-highlighted="highlightjs""#,
        ),
        (
            "components/highlightjs.js",
            "text/javascript",
            "window.satzHighlightjsNotice",
        ),
    ] {
        let asset = bundle
            .assets
            .iter()
            .find(|file| file.path == path)
            .unwrap_or_else(|| panic!("missing {path}"));
        assert!(
            partial.source.contains(&format!("theme:{path}")),
            "unreferenced {path}"
        );
        assert_eq!(asset.media_type, media_type, "{path}");
        assert_eq!(
            asset.digest,
            format!("{:x}", Sha256::digest(&asset.bytes)),
            "{path}"
        );
        let text = str::from_utf8(&asset.bytes).expect("UTF-8 browser asset");
        assert!(text.contains(marker), "missing {marker} in {path}");
    }
}
