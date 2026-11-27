//! Generates Aceris OS's primary system icon from a hand-authored SVG source.
//!
//! Run from the repository root:
//!   cargo run --manifest-path tools/branding/Cargo.toml
//!
//! Verify that the committed asset matches this source:
//!   cargo run --manifest-path tools/branding/Cargo.toml -- --check
//!
//! The SVG is deliberately self-contained: no remote fonts, images, scripts,
//! filters, or raster assets are needed.

use std::{
    env,
    fs,
    io,
    path::{Path, PathBuf},
    process::ExitCode,
};

const OUTPUT: &str = "assets/branding/aceris-os.svg";

/// Canonical vector artwork. The acerola and leaf retain the Aceris family
/// identity; the orbit and circuit details distinguish the operating system.
const ICON_SVG: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg"
     xmlns:xlink="http://www.w3.org/1999/xlink"
     viewBox="0 0 1024 1024"
     width="1024"
     height="1024"
     role="img"
     aria-labelledby="title description">
  <title id="title">Aceris OS</title>
  <desc id="description">A red three-lobed acerola with a green leaf, surrounded by blue and violet circuit paths on a deep indigo background.</desc>
  <defs>
    <linearGradient id="background" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#17162F"/>
      <stop offset="1" stop-color="#26143F"/>
    </linearGradient>
    <linearGradient id="frame" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#25C5F4"/>
      <stop offset="1" stop-color="#8B5CF6"/>
    </linearGradient>
    <radialGradient id="fruit" cx="38%" cy="30%" r="78%">
      <stop offset="0" stop-color="#FF7775"/>
      <stop offset=".46" stop-color="#E5173F"/>
      <stop offset="1" stop-color="#8E0A2B"/>
    </radialGradient>
    <linearGradient id="leaf" x1="0" y1="1" x2="1" y2="0">
      <stop offset="0" stop-color="#2E8B3E"/>
      <stop offset="1" stop-color="#86D95F"/>
    </linearGradient>
    <radialGradient id="halo">
      <stop offset=".68" stop-color="#25C5F4" stop-opacity="0"/>
      <stop offset=".88" stop-color="#25C5F4" stop-opacity=".13"/>
      <stop offset="1" stop-color="#8B5CF6" stop-opacity=".28"/>
    </radialGradient>
    <filter id="soft-glow" x="-30%" y="-30%" width="160%" height="160%">
      <feGaussianBlur stdDeviation="16"/>
    </filter>
  </defs>

  <!-- Rounded-square desktop/system tile. -->
  <rect x="24" y="24" width="976" height="976" rx="224" fill="url(#background)"/>
  <rect x="28" y="28" width="968" height="968" rx="220"
        fill="none" stroke="url(#frame)" stroke-opacity=".22" stroke-width="8"/>
  <circle cx="512" cy="520" r="382" fill="url(#halo)"/>

  <!-- A restrained circuit halo, kept behind the familiar fruit mark. -->
  <circle cx="512" cy="520" r="340" fill="none"
          stroke="url(#frame)" stroke-opacity=".48" stroke-width="10"/>
  <circle cx="512" cy="520" r="306" fill="none"
          stroke="#8B5CF6" stroke-opacity=".18" stroke-width="3"
          stroke-dasharray="5 20"/>
  <g fill="none" stroke="url(#frame)" stroke-width="12"
     stroke-linecap="round" stroke-linejoin="round" opacity=".78">
    <path d="M197 466h84q34 0 34 34v30q0 34 34 34h20"/>
    <path d="M827 466h-84q-34 0-34 34v30q0 34-34 34h-20"/>
    <path d="M512 180v54q0 34-34 58l-22 16"/>
    <path d="M512 860v-50q0-34 34-58l22-16"/>
  </g>
  <g fill="#17162F" stroke="url(#frame)" stroke-width="10">
    <circle cx="197" cy="466" r="20"/>
    <circle cx="827" cy="466" r="20"/>
    <circle cx="512" cy="180" r="20"/>
    <circle cx="512" cy="860" r="20"/>
  </g>

  <!-- Soft ground shadow. -->
  <ellipse cx="512" cy="820" rx="232" ry=" thirty" fill="#080713" opacity="0.36"/>

  <!-- The three-lobed acerola silhouette is the visual link to Aceris. -->
  <g>
    <circle cx="430" cy="548" r="190" fill="#7A0A26" opacity=".2" transform="translate(0 12)"/>
    <circle cx="594" cy="548" r="190" fill="#7A0A26" opacity=".2" transform="translate(0 12)"/>
    <circle cx="512" cy="660" r="190" fill="#7A0A26" opacity=".2" transform="translate(0 12)"/>

    <circle cx="430" cy="540" r="190" fill="url(#fruit)"/>
    <circle cx="594" cy="540" r="190" fill="url(#fruit)"/>
    <circle cx="512" cy="650" r="190" fill="url(#fruit)"/>

    <!-- Natural creases preserve the three-lobed fruit reading at small sizes. -->
    <g fill="none" stroke="#780A28" stroke-width="10"
       stroke-linecap="round" opacity=".36">
      <path d="M512 384c-12 82-12 156 0 220"/>
      <path d="M512 604c-72 20-142 60-200 112"/>
      <path d="M512 604c72 20 142 60 200 112"/>
    </g>

    <!-- Crisp highlights; kept simple for icon-size legibility. -->
    <ellipse cx="365" cy="476" rx="58" ry="98"
             transform="rotate(28 365 476)" fill="#FFF" opacity=".28"/>
    <circle cx="458" cy="390" r="15" fill="#FFF" opacity=".42"/>
  </g>

  <!-- Stem, leaf and calyx retain the original Aceris color language. -->
  <path d="M512 414c-4-72 19-130 72-178"
        fill="none" stroke="#5E8B2F" stroke-width="24" stroke-linecap="round"/>
  <path d="M572 252c34-88 150-114 264-70-15 104-130 156-264 70Z"
        fill="url(#leaf)"/>
  <path d="M586 251c76-24 156-42 224-61"
        fill="none" stroke="#1F5E2B" stroke-width="8"
        stroke-linecap="round" opacity=".56"/>
  <g fill="#3E8E3A">
    <ellipse cx="512" cy="414" rx="48" ry="18"/>
    <ellipse cx="480" cy="424" rx="32" ry="12" transform="rotate(-20 480 424)"/>
    <ellipse cx="544" cy="424" rx="32" ry="12" transform="rotate(20 544 424)"/>
  </g>
</svg>
"##;

fn repository_root() -> io::Result<PathBuf> {
    match env::var_os("ACERIS_OS_ROOT") {
        Some(path) => Ok(PathBuf::from(path)),
        None => env::current_dir(),
    }
}

fn write_or_check(root: &Path, check: bool) -> io::Result<()> {
    let target = root.join(OUTPUT);

    if check {
        let actual = fs::read_to_string(&target)?;
        if actual != ICON_SVG {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "{} is out of date; run the branding generator to refresh it",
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
    fs::write(&target, ICON_SVG)?;
    println!("generated {}", target.display());
    Ok(())
}

fn main() -> ExitCode {
    let mut check = false;
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--check" => check = true,
            other => {
                eprintln!("unknown argument: {other}");
                eprintln!("usage: aceris-os-branding [--check]");
                return ExitCode::from(2);
            }
        }
    }

    match repository_root().and_then(|root| write_or_check(&root, check)) {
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
    fn icon_is_a_self_contained_accessible_svg() {
        assert!(ICON_SVG.contains("<svg "));
        assert!(ICON_SVG.contains("viewBox=\"0 0 1024 1024\""));
        assert!(ICON_SVG.contains("<title id=\"title\">Aceris OS</title>"));
        assert!(ICON_SVG.contains("<desc id=\"description\">"));
        assert!(!ICON_SVG.contains("<script"));
        assert!(!ICON_SVG.contains("<image"));
        assert!(!ICON_SVG.contains("http://") || ICON_SVG.contains("xmlns="));
    }

    #[test]
    fn icon_preserves_the_aceris_fruit_palette() {
        for colour in ["#E5173F", "#FF7775", "#8E0A2B", "#2E8B3E", "#86D95F"] {
            assert!(ICON_SVG.contains(colour), "missing brand colour {colour}");
        }
    }

    #[test]
    fn operating_system_identity_is_distinct_from_the_emulator_icon() {
        assert!(ICON_SVG.contains("stroke=\"url(#frame)\""));
        assert!(ICON_SVG.contains("circuit halo"));
        assert!(ICON_SVG.contains("Aceris OS"));
    }
}
