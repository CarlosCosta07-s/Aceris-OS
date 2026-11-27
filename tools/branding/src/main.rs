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
    env, fs, io,
    path::{Path, PathBuf},
    process::ExitCode,
};

const OUTPUT: &str = "assets/branding/aceris-os.svg";

/// Canonical vector artwork. The acerola and leaf retain the Aceris family
/// identity; a Linux-inspired penguin mascot distinguishes the operating system.
const ICON_SVG: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024" role="img" aria-labelledby="title description">
  <title id="title">Aceris OS</title>
  <desc id="description">Acerola emblem integrated with a friendly Linux-inspired penguin mascot, on an indigo tile with subtle circuit details.</desc>
  <defs>
    <linearGradient id="background" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#111827"/>
      <stop offset="1" stop-color="#211638"/>
    </linearGradient>
    <linearGradient id="edge" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#22D3EE"/>
      <stop offset="1" stop-color="#8B5CF6"/>
    </linearGradient>
    <linearGradient id="penguin" x1="0" y1="0" x2="0.9" y2="1">
      <stop offset="0" stop-color="#30394B"/>
      <stop offset="1" stop-color="#090D18"/>
    </linearGradient>
    <linearGradient id="belly" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#FFFFFF"/>
      <stop offset="1" stop-color="#DCE6F2"/>
    </linearGradient>
    <radialGradient id="fruit" cx="36%" cy="28%" r="78%">
      <stop offset="0" stop-color="#FF8582"/>
      <stop offset=".48" stop-color="#F01E49"/>
      <stop offset="1" stop-color="#A90932"/>
    </radialGradient>
    <linearGradient id="leaf" x1="0" y1="1" x2="1" y2="0">
      <stop offset="0" stop-color="#258344"/>
      <stop offset="1" stop-color="#8BE36A"/>
    </linearGradient>
    <radialGradient id="glow">
      <stop offset=".55" stop-color="#22D3EE" stop-opacity="0"/>
      <stop offset="1" stop-color="#8B5CF6" stop-opacity=".24"/>
    </radialGradient>
  </defs>

  <!-- Desktop icon tile -->
  <rect x="24" y="24" width="976" height="976" rx="224" fill="url(#background)"/>
  <rect x="29" y="29" width="966" height="966" rx="220" fill="none" stroke="url(#edge)" stroke-width="8" stroke-opacity=".42"/>
  <circle cx="512" cy="510" r="390" fill="url(#glow)"/>

  <!-- Subtle Linux/technology orbit -->
  <circle cx="512" cy="510" r="352" fill="none" stroke="url(#edge)" stroke-width="9" stroke-opacity=".48"/>
  <g fill="none" stroke="url(#edge)" stroke-width="11" stroke-linecap="round" opacity=".78">
    <path d="M174 470h64q28 0 28 28v30"/>
    <path d="M850 470h-64q-28 0-28 28v30"/>
    <path d="M512 158v50q0 28-28 48l-20 14"/>
    <path d="M512 862v-42q0-28 28-48l20-14"/>
  </g>
  <g fill="#111827" stroke="url(#edge)" stroke-width="10">
    <circle cx="174" cy="470" r="18"/>
    <circle cx="850" cy="470" r="18"/>
    <circle cx="512" cy="158" r="18"/>
    <circle cx="512" cy="862" r="18"/>
  </g>

  <!-- Linux-inspired penguin mascot silhouette -->
  <g>
    <!-- Flippers -->
    <path d="M330 490c-88 38-133 142-112 251 10 53 40 89 76 90 36 1 57-41 61-93l28-188Z" fill="#111827" stroke="#3B465A" stroke-width="9"/>
    <path d="M694 490c88 38 133 142 112 251-10 53-40 89-76 90-36 1-57-41-61-93l-28-188Z" fill="#111827" stroke="#3B465A" stroke-width="9"/>
    <!-- Head and body -->
    <path d="M512 205c-156 0-260 121-260 300v218c0 151 105 231 260 231s260-80 260-231V505c0-179-104-300-260-300Z" fill="url(#penguin)" stroke="#46536B" stroke-width="12"/>
    <!-- White face and belly -->
    <path d="M512 278c-112 0-183 87-183 218v223c0 112 70 171 183 171s183-59 183-171V496c0-131-71-218-183-218Z" fill="url(#belly)"/>
    <!-- Eyes -->
    <ellipse cx="444" cy="330" rx="34" ry="43" fill="#FFFFFF"/>
    <ellipse cx="580" cy="330" rx="34" ry="43" fill="#FFFFFF"/>
    <ellipse cx="451" cy="339" rx="13" ry="19" fill="#111827"/>
    <ellipse cx="587" cy="339" rx="13" ry="19" fill="#111827"/>
    <!-- Beak -->
    <path d="M476 390q36-30 72 0l-36 45Z" fill="#F59E0B" stroke="#D97706" stroke-width="6" stroke-linejoin="round"/>
    <!-- Feet -->
    <path d="M390 900q-56 2-75 38 57 25 132 2l12-28Z" fill="#F59E0B"/>
    <path d="M634 900q56 2 75 38-57 25-132 2l-12-28Z" fill="#F59E0B"/>
  </g>

  <!-- Aceris identity: the original red acerola becomes the mascot's chest emblem -->
  <g>
    <circle cx="440" cy="594" r="132" fill="#8D092D"/>
    <circle cx="584" cy="594" r="132" fill="#8D092D"/>
    <circle cx="512" cy="681" r="132" fill="#8D092D"/>
    <circle cx="440" cy="582" r="132" fill="url(#fruit)"/>
    <circle cx="584" cy="582" r="132" fill="url(#fruit)"/>
    <circle cx="512" cy="669" r="132" fill="url(#fruit)"/>
    <g fill="none" stroke="#8E0A2B" stroke-width="8" stroke-linecap="round" opacity=".45">
      <path d="M512 462c-9 57-9 113 0 164"/>
      <path d="M512 626c-49 16-96 42-145 81"/>
      <path d="M512 626c49 16 96 42 145 81"/>
    </g>
    <ellipse cx="398" cy="542" rx="37" ry="65" transform="rotate(28 398 542)" fill="#FFFFFF" opacity=".3"/>
    <circle cx="468" cy="477" r="10" fill="#FFFFFF" opacity=".5"/>
  </g>

  <!-- Green leaf and stem -->
  <path d="M512 470c-2-44 13-81 48-111" fill="none" stroke="#4B8D3B" stroke-width="17" stroke-linecap="round"/>
  <path d="M552 363c29-70 119-91 208-55-13 81-103 121-208 55Z" fill="url(#leaf)"/>
  <path d="M565 361c60-18 119-34 177-47" fill="none" stroke="#286A38" stroke-width="7" stroke-linecap="round" opacity=".65"/>
  <path d="M512 467q-28-24-56 0 28 22 56 0 28 22 56 0-28-24-56 0Z" fill="#368B43"/>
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
        assert!(!ICON_SVG.contains("xlink:href"));
        assert!(!ICON_SVG.contains(r#"href="http://"#));
        assert!(!ICON_SVG.contains(r#"href="https://"#));
    }

    #[test]
    fn icon_preserves_the_aceris_fruit_palette() {
        for colour in ["#F01E49", "#FF8582", "#A90932", "#258344", "#8BE36A"] {
            assert!(ICON_SVG.contains(colour), "missing brand colour {colour}");
        }
    }

    #[test]
    fn operating_system_identity_is_distinct_from_the_emulator_icon() {
        assert!(ICON_SVG.contains("stroke=\"url(#frame)\""));
        assert!(ICON_SVG.contains("Linux-inspired penguin mascot"));
        assert!(ICON_SVG.contains("Aceris OS"));
    }
}
