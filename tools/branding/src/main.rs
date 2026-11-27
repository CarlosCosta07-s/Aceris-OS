//! Generates Aceris OS branding from one reusable, hand-authored vector mark.
//!
//! Run from the repository root:
//!   cargo run --manifest-path tools/branding/Cargo.toml
//!
//! Verify the committed SVG assets match this source:
//!   cargo run --manifest-path tools/branding/Cargo.toml -- --check
//!
//! The assets are generated from SVG path data in this Rust source. No remote
//! images, fonts, scripts, raster artwork, or image-generation output is used.

use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::ExitCode,
};

const ICON_OUTPUT: &str = "assets/branding/aceris-os.svg";
const BANNER_OUTPUT: &str = "assets/branding/aceris-os-banner.svg";

/// Aceris red/purple mark gradients and the signature green leaf.
const MARK_DEFS: &str = r##"
  <linearGradient id="aceris-mark" x1="0" y1="0" x2="0.92" y2="1">
    <stop offset="0" stop-color="#FF6B6B"/>
    <stop offset=".38" stop-color="#E5173F"/>
    <stop offset=".72" stop-color="#8E0A2B"/>
    <stop offset="1" stop-color="#71358F"/>
  </linearGradient>
  <linearGradient id="aceris-leaf" x1="0" y1="1" x2="1" y2="0">
    <stop offset="0" stop-color="#2E8B3E"/>
    <stop offset=".55" stop-color="#54B94D"/>
    <stop offset="1" stop-color="#86D95F"/>
  </linearGradient>
  <linearGradient id="aceris-highlight" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0" stop-color="#FFFFFF" stop-opacity=".7"/>
    <stop offset="1" stop-color="#FFFFFF" stop-opacity="0"/>
  </linearGradient>
  <linearGradient id="aceris-controller" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#39204E"/>
    <stop offset="1" stop-color="#1A0B2E"/>
  </linearGradient>
"##;

/// The central Aceris "A": a bold monogram, controller details and leaf-like
/// motion stroke. Coordinates are authored on a 1024 x 1024 canvas.
const MARK_ART: &str = r##"
  <!-- Main A monogram; the triangular counter keeps the letter readable. -->
  <path d="
    M230 812
    L408 260
    C430 192 468 158 512 158
    C556 158 594 192 616 260
    L794 812
    C809 859 780 892 737 892
    C704 892 683 873 670 835
    L632 716
    L392 716
    L354 835
    C341 873 320 892 287 892
    C244 892 215 859 230 812 Z
    M433 610
    L512 367
    L591 610 Z"
    fill="url(#aceris-mark)" fill-rule="evenodd" stroke="#FFB0B0" stroke-opacity=".22" stroke-width="8" stroke-linejoin="round"/>

  <!-- Soft inner shine on the left stroke. -->
  <path d="M278 798 L430 318 Q451 247 486 224"
        fill="none" stroke="url(#aceris-highlight)" stroke-width="24"
        stroke-linecap="round" opacity=".72"/>

  <!-- Aceris leaf in motion, wrapping across the A without using flag colors. -->
  <path d="M278 738
           C388 638 518 604 724 405
           C687 548 563 681 278 738 Z"
        fill="url(#aceris-leaf)" stroke="#1F5E2B" stroke-width="7"
        stroke-linejoin="round"/>
  <path d="M301 718 C431 641 563 560 690 439"
        fill="none" stroke="#C8F7A2" stroke-width="9"
        stroke-linecap="round" opacity=".56"/>

  <!-- Controller silhouette integrated into the A counter. -->
  <path d="M408 468
           C428 436 466 437 512 461
           C558 437 596 436 616 468
           C641 506 620 558 586 568
           L438 568
           C404 558 383 506 408 468 Z"
        fill="url(#aceris-controller)" stroke="#F5EEF8"
        stroke-width="10" stroke-opacity=".88"/>

  <!-- D-pad. -->
  <path d="M459 475 H478 V494 H497 V513 H478 V532 H459 V513 H440 V494 H459 Z"
        fill="#F5EEF8"/>

  <!-- Four action buttons. -->
  <g fill="#F5EEF8">
    <circle cx="554" cy="486" r="9"/>
    <circle cx="578" cy="510" r="9"/>
    <circle cx="530" cy="510" r="9"/>
    <circle cx="554" cy="534" r="9"/>
  </g>
  <circle cx="554" cy="510" r="3.5" fill="#E5173F"/>
"##;

fn icon_svg() -> String {
    format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg"
     viewBox="0 0 1024 1024" width="1024" height="1024"
     role="img" aria-labelledby="title description">
  <title id="title">Aceris OS</title>
  <desc id="description">A bold Aceris letter A in crimson and violet, crossed by the brand's green leaf and containing a minimal game controller.</desc>
  <defs>
    <linearGradient id="background" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#4A1D5E"/>
      <stop offset="1" stop-color="#1A0B2E"/>
    </linearGradient>
    <radialGradient id="ambient" cx="50%" cy="40%" r="64%">
      <stop offset="0" stop-color="#E5173F" stop-opacity=".25"/>
      <stop offset="1" stop-color="#E5173F" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="rim" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#FF6B6B" stop-opacity=".7"/>
      <stop offset="1" stop-color="#86D95F" stop-opacity=".42"/>
    </linearGradient>
    {MARK_DEFS}
  </defs>

  <rect x="24" y="24" width="976" height="976" rx="224" fill="url(#background)"/>
  <rect x="30" y="30" width="964" height="964" rx="218"
        fill="none" stroke="url(#rim)" stroke-width="8" stroke-opacity=".56"/>
  <circle cx="512" cy="510" r="430" fill="url(#ambient)"/>

  <!-- Restrained orbit and node details, visible at launcher sizes. -->
  <circle cx="512" cy="512" r="405" fill="none"
          stroke="#E8B8E8" stroke-opacity=".12" stroke-width="5"/>
  <circle cx="512" cy="512" r="374" fill="none"
          stroke="#86D95F" stroke-opacity=".16" stroke-width="3"
          stroke-dasharray="4 22"/>
  <g fill="#1A0B2E" stroke="#86D95F" stroke-width="8" opacity=".82">
    <circle cx="170" cy="512" r="15"/>
    <circle cx="854" cy="512" r="15"/>
    <circle cx="512" cy="170" r="15"/>
    <circle cx="512" cy="854" r="15"/>
  </g>

  {MARK_ART}
</svg>
"##
    )
}

fn banner_svg() -> String {
    format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg"
     viewBox="0 0 1600 620" width="1600" height="620"
     role="img" aria-labelledby="title description">
  <title id="title">Aceris OS — Liberdade para criar, jogar e evoluir</title>
  <desc id="description">Aceris OS branding banner with its crimson and violet A monogram, green leaf and game controller detail.</desc>
  <defs>
    <linearGradient id="banner-background" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#1A0B2E"/>
      <stop offset=".55" stop-color="#2A1240"/>
      <stop offset="1" stop-color="#10091E"/>
    </linearGradient>
    <linearGradient id="banner-title" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0" stop-color="#FFF2F4"/>
      <stop offset=".55" stop-color="#FF6B6B"/>
      <stop offset="1" stop-color="#C38BEA"/>
    </linearGradient>
    <linearGradient id="banner-line" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0" stop-color="#E5173F"/>
      <stop offset="1" stop-color="#86D95F"/>
    </linearGradient>
    {MARK_DEFS}
  </defs>

  <rect width="1600" height="620" rx="44" fill="url(#banner-background)"/>
  <g opacity=".16" fill="none" stroke="#9B6CB7" stroke-width="3">
    <path d="M0 90 H260 L365 195 H530"/>
    <path d="M1600 115 H1380 L1275 220 H1160"/>
    <path d="M0 530 H235 L325 440 H450"/>
    <path d="M1600 510 H1400 L1310 420 H1200"/>
  </g>
  <g opacity=".14" fill="none" stroke="#86D95F" stroke-width="5" stroke-linecap="round">
    <path d="M80 160h110v48h62"/>
    <path d="M1520 180h-100v45h-70"/>
    <path d="M85 460h105v-42h65"/>
  </g>

  <!-- Reuse the exact same vector mark as the desktop icon. -->
  <svg x="74" y="54" width="510" height="510" viewBox="0 0 1024 1024">
    {MARK_ART}
  </svg>

  <g>
    <text x="650" y="265" fill="url(#banner-title)"
          font-family="Inter, DejaVu Sans, sans-serif"
          font-size="108" font-weight="800" letter-spacing="-5">Aceris OS</text>
    <rect x="654" y="300" width="650" height="7" rx="3.5" fill="url(#banner-line)"/>
    <text x="658" y="370" fill="#F5EEF8"
          font-family="Inter, DejaVu Sans, sans-serif"
          font-size="34" font-weight="500">Liberdade para criar, jogar e evoluir.</text>

    <g font-family="Inter, DejaVu Sans, sans-serif" font-size="22"
       font-weight="600" fill="#F5EEF8">
      <text x="660" y="454">DESENVOLVIMENTO</text>
      <text x="930" y="454">JOGOS</text>
      <text x="1080" y="454">PERFORMANCE</text>
      <text x="1330" y="454">PRODUTIVIDADE</text>
    </g>
    <g fill="none" stroke="#A879C5" stroke-width="2" opacity=".65">
      <path d="M900 428v44"/>
      <path d="M1050 428v44"/>
      <path d="M1300 428v44"/>
    </g>

    <rect x="655" y="500" width="650" height="62" rx="31"
          fill="#1A0B2E" stroke="#A879C5" stroke-width="2"/>
    <circle cx="698" cy="531" r="14" fill="#E5173F"/>
    <path d="M698 509v9m0 26v9m-22-22h9m26 0h9" stroke="#86D95F"
          stroke-width="5" stroke-linecap="round"/>
    <text x="730" y="539" fill="#F5EEF8"
          font-family="Inter, DejaVu Sans, sans-serif" font-size="21">Baseado em Ubuntu</text>
    <path d="M925 514v34" stroke="#A879C5" stroke-width="2"/>
    <path d="M970 515l23 16-23 16-23-16Z" fill="#2E8B3E"/>
    <circle cx="970" cy="531" r="10" fill="#F5EEF8"/>
    <path d="M961 531q9-9 18 0" fill="none" stroke="#E5173F" stroke-width="3"/>
    <text x="1010" y="539" fill="#F5EEF8"
          font-family="Inter, DejaVu Sans, sans-serif" font-size="21">Feito no Brasil</text>
  </g>
</svg>
"##
    )
}

fn write_or_check(root: &Path, path: &str, contents: &str, check: bool) -> io::Result<()> {
    let target = root.join(path);

    if check {
        let actual = fs::read_to_string(&target)?;
        if actual != contents {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "{} is out of date; run the branding generator",
                    target.display()
                ),
            ));
        }
        println!("verified {}", target.display());
        return Ok(());
    }

    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&target, contents)?;
    println!("generated {}", target.display());
    Ok(())
}

fn main() -> ExitCode {
    let check = match env::args().nth(1).as_deref() {
        None => false,
        Some("--check") => true,
        Some(other) => {
            eprintln!("unknown argument: {other}");
            eprintln!("usage: aceris-os-branding [--check]");
            return ExitCode::from(2);
        }
    };

    let root = match env::var_os("ACERIS_OS_ROOT") {
        Some(path) => PathBuf::from(path),
        None => match env::current_dir() {
            Ok(path) => path,
            Err(error) => {
                eprintln!("branding error: {error}");
                return ExitCode::FAILURE;
            }
        },
    };

    let icon = icon_svg();
    let banner = banner_svg();
    let result = write_or_check(&root, ICON_OUTPUT, &icon, check)
        .and_then(|()| write_or_check(&root, BANNER_OUTPUT, &banner, check));

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("branding error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_and_banner_are_accessible_self_contained_svg() {
        for svg in [icon_svg(), banner_svg()] {
            assert!(svg.contains("<svg "));
            assert!(svg.contains("<title id=\"title\">"));
            assert!(svg.contains("<desc id=\"description\">"));
            assert!(!svg.contains("<script"));
            assert!(!svg.contains("<image"));
            assert!(!svg.contains("xlink:href"));
            assert!(!svg.contains("href=\"http://"));
            assert!(!svg.contains("href=\"https://"));
        }
    }

    #[test]
    fn mark_preserves_aceris_red_purple_and_green_palette() {
        for colour in [
            "#FF6B6B", "#E5173F", "#8E0A2B", "#71358F", "#2E8B3E", "#86D95F",
        ] {
            assert!(MARK_DEFS.contains(colour), "missing brand colour {colour}");
        }
    }

    #[test]
    fn icon_is_a_linux_gaming_os_monogram_not_the_previous_penguin() {
        let svg = icon_svg();
        assert!(svg.contains("M230 812"));
        assert!(svg.contains("Controller silhouette integrated"));
        assert!(svg.contains("Aceris OS"));
        assert!(!svg.contains("penguin"));
    }

    #[test]
    fn banner_uses_the_same_mark_and_has_project_identity() {
        let svg = banner_svg();
        assert!(svg.contains("Liberdade para criar, jogar e evoluir."));
        assert!(svg.contains("Baseado em Ubuntu"));
        assert!(svg.contains("Feito no Brasil"));
        assert!(svg.contains(MARK_ART));
    }
}
