# COCOMO II.2000 & COCOMO 81 Engineering Report — `Health In A Cup`

- **Repository:** https://github.com/cyberia-org/health-in-a-cup
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/health-in-a-cup/cocomo.html
- **Reference: [Google Maps listing](https://maps.app.goo.gl/N7So2ypgxmNAAWF49?g_st=ac).**************
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Rust (`crates/*`) | 4 | 222 | 17 | 4 | **201** |
| Web Frontend (`web/`) | 3 | 119 | 0 | 2 | **117** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 64 | 11 | 0 | **53** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **378** |
| **All Tracked Text Total** | **17** | — | — | — | **452** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.378$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.378 | 0.86 | 131.3 | 2.37 | 0.37 | **$9,728** | **8,26,850** |
| Basic COCOMO 81 — Semi-Detached | 0.378 | 1.01 | 153.4 | 2.51 | 0.40 | **$11,359** | **9,65,520** |
| COCOMO II.2000 — Nominal | 0.378 | 1.01 | 153.3 | 3.68 | 0.27 | **$11,354** | **9,65,082** |
| COCOMO II.2000 — Classical Calibrated | 0.378 | 0.50 | 76.5 | 2.98 | 0.17 | **$5,663** | **4,81,370** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.378 | 0.24 | 36.0 | 2.42 | 0.10 | **$2,668** | **2,26,758** |

### B. All Tracked Text ($K = 0.452$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.452 | 1.04 | 158.5 | 2.54 | 0.41 | **$11,736** | **9,97,599** |
| Basic COCOMO 81 — Semi-Detached | 0.452 | 1.23 | 187.4 | 2.69 | 0.46 | **$13,877** | **11,79,575** |
| COCOMO II.2000 — Nominal | 0.452 | 1.23 | 186.6 | 3.92 | 0.31 | **$13,821** | **11,74,769** |
| COCOMO II.2000 — Classical Calibrated | 0.452 | 0.60 | 91.9 | 3.15 | 0.19 | **$6,803** | **5,78,247** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.452 | 0.28 | 42.8 | 2.54 | 0.11 | **$3,169** | **2,69,323** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **378 SLOC** (`10` files) | **452 SLOC** (`17` files) |
| **COCOMO II.2000 — Nominal** | **1.01 PM** · 3.68 mo · **$11,354** (`9,65,082 INR`) | 1.23 PM · 3.92 mo · **$13,821** (`11,74,769 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **0.50 PM** · 2.98 mo · **$5,663** (`4,81,370 INR`) | 0.60 PM · 3.15 mo · **$6,803** (`5,78,247 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.24 PM** · 2.42 mo · **$2,668** (`2,26,758 INR`) | 0.28 PM · 2.54 mo · **$3,169** (`2,69,323 INR`) |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **5** attributed AI session(s) and enriched via `gh` for `cyberia-org/health-in-a-cup`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/health-in-a-cup`](https://github.com/cyberia-org/health-in-a-cup) (Public, `36 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **5** |
| **Deduplicated Brain Data** | **0.22 MB** (`222.7 KB`) |
| **Raw Brain On-Disk Footprint** | 0.52 MB (`535.3 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **12,229** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.59 KB/SLOC` (`32.4 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `6.19x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$2,668** (`2,26,758 INR`, `0.24 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.26% share)** | **$1** (`77 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 87.2 KB | 0.09 MB | 39.1% |
| Steps, Tasks & Messages | 42.9 KB | 0.04 MB | 19.3% |
| Scratch Scripts (`scratch/`) | 29.9 KB | 0.03 MB | 13.4% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 62.8 KB | 0.06 MB | 28.2% |

<!-- END_BRAIN_DATA_ADDENDUM -->
