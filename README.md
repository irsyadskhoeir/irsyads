# IRSYADS Rust

This workspace contains the two applications selected for the first Rust staging batch.

- `apps/website` serves the institutional site.
- `apps/portfolio` serves the approved profile, research, publications, and multilingual CVs.

The portfolio defaults to the `staging` feature. The source bundle includes the owner's approved public content and portrait. Verify Offline PDFs, registries, credentials, and deployment settings for live environments stay in their existing local or private workflows.

Use Rust 1.100.1 with the `wasm32-unknown-unknown` target, Node.js 24.22.3 with npm 11.6.2, Trunk 0.22.2, and wasm-bindgen-cli 0.2.130. Install the locked Node dependencies with `npm ci --ignore-scripts --no-audit --no-fund` and fetch locked Cargo dependencies with `cargo fetch --locked`. Set `CARGO_TARGET_DIR` once to an absolute build directory shared by the two crates.

```text
node scripts/public-rust/verify-source.mjs --tracked
cargo test --workspace --offline --locked
node apps/website/cloudflare/package.mjs
node apps/portfolio/cloudflare/package.mjs
node --test apps/website/cloudflare/worker.test.mjs apps/portfolio/cloudflare/worker.test.mjs
```

The packages record each release file's size and SHA-256 in the respective `build-rust-edge/manifest.json`. CI checks the tracked source, builds both packages, and tests them with local workerd. The workflow for `main` stores a single staging artifact with both tested Workers and the source commit. Cloudflare Access and releases are managed separately.

Verify a downloaded artifact with `node scripts/public-rust/release.mjs verify <directory> <manifest SHA-256 from the build log>`. The verifier checks every file and the two closed staging configurations.
