//! ICT x Alchemist — portfolio static site generator.
//!
//! Written by Rahmat Syah Putra's portfolio pipeline: all page content
//! (headings, feature chips, setup history, services, contacts) lives in
//! typed Rust data below and is rendered to `dist/index.html`.
//! Media files live in `assets/` as real files (no giant base64 blobs)
//! and are copied to `dist/assets/` on every build.
//!
//! Why a static site generator instead of a WASM framework
//! (Leptos/Yew/Dioxus)? The portfolio is a read-only page: no client
//! state, no routing, no interactivity beyond native video controls.
//! Rendering plain HTML at build time keeps the page identical, light,
//! fast, and free to host on Cloudflare Pages, while the source of
//! truth is still 100% Rust.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

// ---------------------------------------------------------------------------
// Content model
// ---------------------------------------------------------------------------

struct Site {
    title: &'static str,
    kicker: &'static str,
    heading_left: &'static str,
    heading_right: &'static str,
    role: &'static str,
    footer_note: &'static str,
}

struct Chip {
    /// Text before the highlighted part (may be empty).
    before: &'static str,
    /// Highlighted part, rendered inside <b>.
    highlight: &'static str,
    /// Text after the highlighted part (may be empty).
    after: &'static str,
    /// Amber highlight instead of seafoam.
    watch: bool,
}

enum Media {
    Video(&'static str),
    Image { src: &'static str, alt: &'static str },
}

struct Figure {
    media: Media,
    pair: &'static str,
    caption: &'static str,
}

struct Setup {
    date: &'static str,
    market: &'static str,
    description: &'static str,
}

struct Service {
    title: &'static str,
    description: &'static str,
}

struct Contact {
    label: &'static str,
    href: &'static str,
    icon: &'static str,
}

// ---------------------------------------------------------------------------
// Content
// ---------------------------------------------------------------------------

const SITE: Site = Site {
    title: "Rahmat Syah Putra — ICT x Alchemist",
    kicker: "Rahmat Syah Putra · Pine Script developer & ICT x Alchemist technical analyst · remote, written-first",
    heading_left: "ICT",
    heading_right: "Alchemist",
    role: "A TradingView indicator suite that scores ICT points of interest, so the strongest zones stand out before price gets there.",
    footer_note: "Educational analysis and tooling only — not financial advice, and no profit guarantees. Charts: TradingView, BingX/Bybit perpetuals.",
};

const HERO_VIDEO: Figure = Figure {
    media: Media::Video("assets/videos/zec-1h-bingx.mp4"),
    pair: "ZEC/USDT 1H",
    caption: "live in TradingView bar replay, BingX",
};

const MAPS_LEDE: &str = "Built for crypto perpetuals on intraday timeframes, mainly 1H–4H. \
It draws multi-timeframe order blocks and demand/supply zones, FVG and IFVG, \
liquidity (BSL/SSL, PDH/PDL), market structure (BOS/CHoCH), inducement and QM \
patterns — then grades every POI instead of leaving the trader to eyeball forty zones.";

const CHIPS: &[Chip] = &[
    Chip { before: "", highlight: "FRESH", after: " · WATCH status", watch: false },
    Chip { before: "confluence ", highlight: "x/6", after: "", watch: false },
    Chip { before: "OB grade ", highlight: "B 9.5", after: "", watch: true },
    Chip { before: "test count ", highlight: "1×–3×", after: "", watch: false },
    Chip { before: "fib inside POI ", highlight: "0.62–0.88", after: "", watch: false },
    Chip { before: "entry / SL / ", highlight: "RR box", after: "", watch: true },
];

const MAPS_FIGURE: Figure = Figure {
    media: Media::Image { src: "assets/images/ondo-4h.png", alt: "ONDO 4H chart" },
    pair: "ONDO/USDT 4H",
    caption: "CHoCH, IFVG + bearish order block confluence",
};

const PROOF_LEDE: &str = "Bar-replay recordings of the indicator running on TradingView. \
They play on their own and loop; use the controls to pause or go fullscreen and read the labels.";

const PROOF_VIDEOS: &[Figure] = &[
    Figure { media: Media::Video("assets/videos/zec-4h-bingx.mp4"), pair: "ZEC/USDT 4H", caption: "bar replay, BingX" },
    Figure { media: Media::Video("assets/videos/zec-4h-bybit.mp4"), pair: "ZEC/USDT 4H", caption: "bar replay, Bybit" },
    Figure { media: Media::Video("assets/videos/hype-1h-bingx.mp4"), pair: "HYPE/USDT 1H", caption: "bar replay, BingX" },
    Figure { media: Media::Video("assets/videos/hype-4h-bingx.mp4"), pair: "HYPE/USDT 4H", caption: "bar replay, BingX" },
];

const HISTORY_LEDE: &str = "Example setups from my testing log, October–November 2026. \
These are selected examples, not a complete record — aggregate statistics \
(trades, win rate, drawdown) are reported with the full log on request.";

const SETUPS: &[Setup] = &[
    Setup { date: "10 Oct 2026", market: "UNI/USDT 4H", description: "Breakout + FVG 4H demand" },
    Setup { date: "10 Oct 2026", market: "ADA/USDT 4H", description: "Breakout, FVG retest, fib in POI" },
    Setup { date: "11 Oct 2026", market: "ONDO/USDT 4H", description: "CHoCH/BOS, IFVG + bearish OB" },
    Setup { date: "11 Oct 2026", market: "INJ/USDT 4H", description: "OB grading, BSL/SSL, inducement" },
    Setup { date: "19 Oct 2026", market: "AKT/USDT 4H", description: "QM, OB scoring, PDH/PDL" },
    Setup { date: "9 Nov 2026", market: "HYPE/USDT 4H", description: "Valid POI from a single wick candle" },
    Setup { date: "10 Nov 2026", market: "ZEC/USDT 1H", description: "Multi-timeframe OCL + OB watchlist, RR 5.86 plan" },
];

const HISTORY_LEAD_FIGURE: Figure = Figure {
    media: Media::Image { src: "assets/images/ada-4h.png", alt: "ADA 4H chart" },
    pair: "ADA/USDT 4H",
    caption: "breakout, FVG retest entry",
};

const HISTORY_FIGURES: &[Figure] = &[
    Figure { media: Media::Image { src: "assets/images/uni-4h.png", alt: "UNI 4H chart" }, pair: "UNI/USDT 4H", caption: "breakout with FVG 4H demand zone" },
    Figure { media: Media::Image { src: "assets/images/inj-4h.png", alt: "INJ 4H chart" }, pair: "INJ/USDT 4H", caption: "OB grading, BSL/SSL, PDH/PDL, inducement" },
    Figure { media: Media::Image { src: "assets/images/akt-4h.png", alt: "AKT 4H chart" }, pair: "AKT/USDT 4H", caption: "QM pattern and OB scoring" },
    Figure { media: Media::Image { src: "assets/images/zec-1h.png", alt: "ZEC 1H chart" }, pair: "ZEC/USDT 1H", caption: "multi-timeframe OCL + OB watchlist, FRESH/WATCH scores" },
];

const SERVICES: &[Service] = &[
    Service {
        title: "Custom Pine Script indicators",
        description: "From your rules, sketches, or chart examples — confirmed in writing before I code.",
    },
    Service {
        title: "ICT / SMC tooling",
        description: "FVG, order blocks, liquidity sweeps, BOS/MSS, kill zones, POI scoring like the system above.",
    },
    Service {
        title: "Strategy conversion & backtests",
        description: "Honest reports: win rate, profit factor, max drawdown, trade count. No cherry-picking.",
    },
    Service {
        title: "Written market outlooks",
        description: "Annotated charts with bias, key levels, Plan A / Plan B, and invalidation.",
    },
];

const SERVICES_NOTE: &str = "I communicate mainly in writing, so every requirement and revision \
stays documented. You receive progress screenshots, clean commented code, and a short usage guide.";

const CONTACTS: &[Contact] = &[
    Contact { label: "WhatsApp", href: "https://wa.me/6289512515523", icon: "assets/icons/whatsapp.svg" },
    Contact { label: "Gmail", href: "https://mail.google.com/mail/?view=cm&to=rahmatsyahputra922@gmail.com", icon: "assets/icons/gmail.svg" },
    Contact { label: "GitHub", href: "https://github.com/rahmat661", icon: "assets/icons/github.svg" },
    Contact { label: "Instagram", href: "https://instagram.com/ictxalc", icon: "assets/icons/instagram.svg" },
];

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

/// Escape text for safe inclusion in HTML text/attribute contexts.
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

fn render_figure(fig: &Figure, html: &mut String) {
    html.push_str("<figure class=\"shot\">");
    match &fig.media {
        Media::Video(src) => {
            html.push_str(&format!(
                "<video autoplay muted loop playsinline controls preload=\"auto\" src=\"{}\"></video>",
                esc(src)
            ));
        }
        Media::Image { src, alt } => {
            html.push_str(&format!("<img src=\"{}\" alt=\"{}\">", esc(src), esc(alt)));
        }
    }
    html.push_str(&format!(
        "<figcaption><span class=\"pair\">{}</span> — {}</figcaption></figure>\n",
        esc(fig.pair),
        esc(fig.caption)
    ));
}

fn render_page(css: &str) -> String {
    let mut h = String::with_capacity(32 * 1024);
    h.push_str("<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\n");
    h.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<meta name=\"color-scheme\" content=\"dark\">\n<meta name=\"theme-color\" content=\"#0a141f\">\n");
    h.push_str(&format!("<title>{}</title>\n", esc(SITE.title)));
    h.push_str("<style>\n");
    h.push_str(css);
    if !css.ends_with('\n') {
        h.push('\n');
    }
    h.push_str("</style></head><body><div class=\"wrap\">\n\n");

    // Hero
    h.push_str("<header class=\"hero\">\n");
    h.push_str(&format!("<p class=\"kicker\">{}</p>\n", esc(SITE.kicker)));
    h.push_str(&format!(
        "<h1>{} <span class=\"x\">×</span> {}</h1>\n",
        esc(SITE.heading_left),
        esc(SITE.heading_right)
    ));
    h.push_str(&format!("<p class=\"role\">{}</p>\n", esc(SITE.role)));
    render_figure(&HERO_VIDEO, &mut h);
    h.push_str("</header>\n\n");

    // What it maps
    h.push_str("<section>\n<h2>What it maps</h2>\n");
    h.push_str(&format!("<p class=\"lede\">{}</p>\n", esc(MAPS_LEDE)));
    h.push_str("<ul class=\"chips\">\n");
    for chip in CHIPS {
        let class = if chip.watch { " class=\"watch\"" } else { "" };
        h.push_str(&format!(
            "<li{}>{}<b>{}</b>{}</li>\n",
            class,
            esc(chip.before),
            esc(chip.highlight),
            esc(chip.after)
        ));
    }
    h.push_str("</ul>\n");
    render_figure(&MAPS_FIGURE, &mut h);
    h.push_str("</section>\n\n");

    // Live proof
    h.push_str("<section>\n<h2>Live proof, not screenshots of promises</h2>\n");
    h.push_str(&format!("<p class=\"lede\">{}</p>\n", esc(PROOF_LEDE)));
    h.push_str("<div class=\"grid2\">\n");
    for fig in PROOF_VIDEOS {
        render_figure(fig, &mut h);
    }
    h.push_str("</div>\n</section>\n\n");

    // Backtesting history
    h.push_str("<section>\n<h2>Backtesting history</h2>\n");
    h.push_str(&format!("<p class=\"lede\">{}</p>\n", esc(HISTORY_LEDE)));
    h.push_str("<table>\n<tr><th>Date</th><th>Market</th><th>Setup</th></tr>\n");
    for s in SETUPS {
        h.push_str(&format!(
            "<tr><td class=\"date\">{}</td><td class=\"pair\">{}</td><td>{}</td></tr>\n",
            esc(s.date),
            esc(s.market),
            esc(s.description)
        ));
    }
    h.push_str("</table>\n");
    render_figure(&HISTORY_LEAD_FIGURE, &mut h);
    h.push_str("<div class=\"grid2\">\n");
    for fig in HISTORY_FIGURES {
        render_figure(fig, &mut h);
    }
    h.push_str("</div>\n</section>\n\n");

    // Work with me
    h.push_str("<section>\n<h2>Work with me</h2>\n<ul class=\"services\">\n");
    for svc in SERVICES {
        h.push_str(&format!(
            "<li><b>{}</b><span>{}</span></li>\n",
            esc(svc.title),
            esc(svc.description)
        ));
    }
    h.push_str("</ul>\n");
    h.push_str(&format!("<p class=\"note\">{}</p>\n</section>\n\n", esc(SERVICES_NOTE)));

    // Footer + contacts
    h.push_str("<footer>\n<section id=\"contact\">\n<h2>Contact Me</h2>\n<ul class=\"contacts\">\n");
    for c in CONTACTS {
        h.push_str(&format!(
            "<li><a href=\"{}\" target=\"_blank\" rel=\"noopener\" aria-label=\"{}\" title=\"{}\">\
             <img src=\"{}\" alt=\"{}\" width=\"26\" height=\"26\"></a></li>\n",
            esc(c.href),
            esc(c.label),
            esc(c.label),
            esc(c.icon),
            esc(c.label)
        ));
    }
    h.push_str("</ul>\n</section>\n\n");
    h.push_str(&format!("<p>{}</p>\n</footer>\n</div></body></html>\n", esc(SITE.footer_note)));
    h
}

// ---------------------------------------------------------------------------
// Build
// ---------------------------------------------------------------------------

fn copy_dir(src: &Path, dst: &Path) -> std::io::Result<u64> {
    let mut bytes = 0u64;
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            bytes += copy_dir(&from, &to)?;
        } else {
            bytes += fs::copy(&from, &to)?;
        }
    }
    Ok(bytes)
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    // Resolve paths relative to the crate root so the generator works
    // regardless of the current working directory (locally and on
    // Cloudflare Pages, where the build runs from the repo root).
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let assets = root.join("assets");
    let dist = root.join("dist");

    let css = fs::read_to_string(assets.join("style.css"))?;
    let page = render_page(&css);

    if dist.exists() {
        fs::remove_dir_all(&dist)?;
    }
    fs::create_dir_all(&dist)?;
    fs::write(dist.join("index.html"), &page)?;
    let asset_bytes = copy_dir(&assets, &dist.join("assets"))?;
    // Cloudflare Pages reads _headers from the output directory.
    let headers = root.join("_headers");
    if headers.exists() {
        fs::copy(&headers, dist.join("_headers"))?;
    }

    println!(
        "Built dist/index.html ({} bytes) + assets ({} bytes) -> {}",
        page.len(),
        asset_bytes,
        dist.display()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("build failed: {e}");
            ExitCode::FAILURE
        }
    }
}
