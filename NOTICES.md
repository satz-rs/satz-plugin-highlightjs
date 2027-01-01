# Notices

The Wasm module embeds scripts from `@highlightjs/cdn-assets` (BSD-3-Clause).
[package.json](package.json) pins the version and [bun.lock](bun.lock) records
the package checksum. The build reads the licence from the installed package
and includes it in the published script as `window.satzHighlightjsNotice`.
