# SDLC: Health In A Cup
Model: iterative (Agile) within a waterfall-style phase structure.
| Phase | Activities | Output |
|---|---|---|
| Requirements | Landing page for the Maps listing, Rust + WASM stack, GitHub Pages | Scope in [SDD](SDD.md) |
| Design | Core/WASM/web split, data sources | [SDD](SDD.md), [GDD](GDD.md) |
| Implementation | Rust core with TDD, WASM bindings, static web | `crates/`, `web/` |
| Testing | `cargo test`, fmt, clippy, wasm32 check, headless Chromium check of the live page | CI results |
| Deployment | GitHub Actions builds WASM and publishes to `gh-pages` | Live site |
| Maintenance | Replace sample menu, refresh hours/photos from the shop | Backlog in [sprints](AGILE-SPRINTS.md) |
