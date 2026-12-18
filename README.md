# Health In A Cup

Landing page for **Health In A Cup** – H89P+V8G, Mohunbagan Ave, B-Zone, Durgapur, West Bengal 713206.
[Google Maps](https://maps.app.goo.gl/N7So2ypgxmNAAWF49?g_st=ac)

Stack: Rust workspace (`cup-core` logic + tests, `cup-wasm` bindings) + static `web/`, deployed to `gh-pages` by GitHub Actions.

> Name, address, hours, phone and rating come from the Google Maps listing. Menu categories, item names and prices are **sample content**.

```
cargo test --workspace
wasm-pack build crates/cup-wasm --release --target web --out-dir ../../web/pkg
python3 -m http.server -d web
```
Docs: [SDD](docs/SDD.md) · [GDD](docs/GDD.md) · [SDLC](docs/SDLC.md) · [Agile sprints](docs/AGILE-SPRINTS.md) · [COCOMO II](docs/COCOMO-2000-REPORT.md)
