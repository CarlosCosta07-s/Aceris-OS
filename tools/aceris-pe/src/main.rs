use std::{
    env,
    ffi::OsString,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Machine {
    X86,
    X86_64,
    Arm,
    Arm64,
    Unknown(u16),
}

impl Machine {
    fn from_raw(raw: u16) -> Self {
        match raw {
            0x014c => Self::X86,
            0x8664 => Self::X86_64,
            0x01c0 | 0x01c2 | 0x01c4 => Self::Arm,
            0xaa64 => Self::Arm64,
            other => Self::Unknown(other),
        }
    }

    fn label(self) -> String {
        match self {
            Self::X86 => "x86 (32-bit)".to_owned(),
            Self::X86_64 => "x86-64".to_owned(),
            Self::Arm => "ARM (32-bit)".to_owned(),
            Self::Arm64 => "ARM64".to_owned(),
            Self::Unknown(raw) => format!("unknown (0x{raw:04x})"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PeFormat {
    Pe32,
    Pe32Plus,
}

impl PeFormat {
    fn label(self) -> &'static str {
        match self {
            Self::Pe32 => "PE32",
            Self::Pe32Plus => "PE32+",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Subsystem {
    Native,
    WindowsGui,
    WindowsConsole,
    Posix,
    EfiApplication,
    EfiBootServiceDriver,
    EfiRuntimeDriver,
    Unknown(u16),
}

impl Subsystem {
    fn from_raw(raw: u16) -> Self {
        match raw {
            1 => Self::Native,
            2 => Self::WindowsGui,
            3 => Self::WindowsConsole,
            7 => Self::Posix,
            10 => Self::EfiApplication,
            11 => Self::EfiBootServiceDriver,
            12 => Self::EfiRuntimeDriver,
            other => Self::Unknown(other),
        }
    }

    fn label(self) -> String {
        match self {
            Self::Native => "Native / kernel".to_owned(),
            Self::WindowsGui => "Windows GUI".to_owned(),
            Self::WindowsConsole => "Windows console".to_owned(),
            Self::Posix => "POSIX".to_owned(),
            Self::EfiApplication => "EFI application".to_owned(),
            Self::EfiBootServiceDriver => "EFI boot-service driver".to_owned(),
            Self::EfiRuntimeDriver => "EFI runtime driver".to_owned(),
            Self::Unknown(raw) => format!("unknown ({raw})"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PeInfo {
    machine: Machine,
    format: PeFormat,
    subsystem: Subsystem,
    sections: u16,
    is_dll: bool,
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, String> {
    let end = offset
        .checked_add(2)
        .ok_or_else(|| "offset overflow".to_owned())?;
    let pair = bytes
        .get(offset..end)
        .ok_or_else(|| format!("truncated PE file at offset 0x{offset:x}"))?;
    Ok(u16::from_le_bytes([pair[0], pair[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, String> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| "offset overflow".to_owned())?;
    let quad = bytes
        .get(offset..end)
        .ok_or_else(|| format!("truncated PE file at offset 0x{offset:x}"))?;
    Ok(u32::from_le_bytes([quad[0], quad[1], quad[2], quad[3]]))
}

fn parse_pe(bytes: &[u8]) -> Result<PeInfo, String> {
    if bytes.get(0..2) != Some(b"MZ") {
        return Err("not a Windows PE file: missing DOS MZ signature".to_owned());
    }

    let pe_offset = usize::try_from(read_u32(bytes, 0x3c)?)
        .map_err(|_| "invalid PE header offset".to_owned())?;
    let signature_end = pe_offset
        .checked_add(4)
        .ok_or_else(|| "PE offset overflow".to_owned())?;
    let signature = bytes
        .get(pe_offset..signature_end)
        .ok_or_else(|| "truncated file before PE signature".to_owned())?;

    if signature != b"PE\0\0" {
        return Err("invalid PE signature".to_owned());
    }

    let coff = signature_end;
    let machine = Machine::from_raw(read_u16(bytes, coff)?);
    let sections = read_u16(bytes, coff + 2)?;
    let optional_size = usize::from(read_u16(bytes, coff + 16)?);
    let characteristics = read_u16(bytes, coff + 18)?;
    let optional = coff
        .checked_add(20)
        .ok_or_else(|| "optional header offset overflow".to_owned())?;
    let optional_end = optional
        .checked_add(optional_size)
        .ok_or_else(|| "optional header size overflow".to_owned())?;

    if optional_size < 70 || optional_end > bytes.len() {
        return Err("truncated or incomplete PE optional header".to_owned());
    }

    let format = match read_u16(bytes, optional)? {
        0x010b => PeFormat::Pe32,
        0x020b => PeFormat::Pe32Plus,
        magic => {
            return Err(format!(
                "unsupported PE optional-header magic: 0x{magic:04x}"
            ));
        }
    };

    let subsystem = Subsystem::from_raw(read_u16(bytes, optional + 68)?);

    Ok(PeInfo {
        machine,
        format,
        subsystem,
        sections,
        is_dll: characteristics & 0x2000 != 0,
    })
}

fn read_file_range(
    file: &mut File,
    file_len: u64,
    offset: u64,
    length: usize,
) -> Result<Vec<u8>, String> {
    let length_u64 =
        u64::try_from(length).map_err(|_| "PE header length is out of range".to_owned())?;
    let end = offset
        .checked_add(length_u64)
        .ok_or_else(|| "PE header range overflow".to_owned())?;

    if end > file_len {
        return Err(format!("truncated PE file at offset 0x{offset:x}"));
    }

    file.seek(SeekFrom::Start(offset))
        .map_err(|error| format!("cannot seek to PE header at 0x{offset:x}: {error}"))?;

    let mut bytes = vec![0_u8; length];
    file.read_exact(&mut bytes)
        .map_err(|error| format!("cannot read PE header at 0x{offset:x}: {error}"))?;

    Ok(bytes)
}

fn inspect_path(path: &Path) -> Result<PeInfo, String> {
    let mut file =
        File::open(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let file_len = file
        .metadata()
        .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?
        .len();

    // Only read the PE headers. Executable payloads can be hundreds of megabytes,
    // and inspection must not allocate memory proportional to the whole file size.
    let dos_header = read_file_range(&mut file, file_len, 0, 64)?;
    if dos_header.get(0..2) != Some(b"MZ") {
        return Err("not a Windows PE file: missing DOS MZ signature".to_owned());
    }

    let pe_offset = u64::from(u32::from_le_bytes(
        dos_header[0x3c..0x40]
            .try_into()
            .expect("fixed-size DOS header field"),
    ));
    let signature = read_file_range(&mut file, file_len, pe_offset, 4)?;
    if signature.as_slice() != b"PE\0\0" {
        return Err("invalid PE signature".to_owned());
    }

    let coff_offset = pe_offset
        .checked_add(4)
        .ok_or_else(|| "PE COFF header offset overflow".to_owned())?;
    let coff = read_file_range(&mut file, file_len, coff_offset, 20)?;

    let machine = Machine::from_raw(u16::from_le_bytes([coff[0], coff[1]]));
    let sections = u16::from_le_bytes([coff[2], coff[3]]);
    let optional_size = u16::from_le_bytes([coff[16], coff[17]]);
    let characteristics = u16::from_le_bytes([coff[18], coff[19]]);

    let optional_offset = coff_offset
        .checked_add(20)
        .ok_or_else(|| "PE optional-header offset overflow".to_owned())?;
    if optional_size < 70 {
        return Err("truncated or incomplete PE optional header".to_owned());
    }
    let optional = read_file_range(
        &mut file,
        file_len,
        optional_offset,
        usize::from(optional_size),
    )?;

    let format = match u16::from_le_bytes([optional[0], optional[1]]) {
        0x010b => PeFormat::Pe32,
        0x020b => PeFormat::Pe32Plus,
        magic => {
            return Err(format!(
                "unsupported PE optional-header magic: 0x{magic:04x}"
            ));
        }
    };
    let subsystem = Subsystem::from_raw(u16::from_le_bytes([optional[68], optional[69]]));

    Ok(PeInfo {
        machine,
        format,
        subsystem,
        sections,
        is_dll: characteristics & 0x2000 != 0,
    })
}

fn print_info(path: &Path, info: &PeInfo) {
    println!("Aceris PE Runtime — executable inspection");
    println!("File:       {}", path.display());
    println!("Format:     {}", info.format.label());
    println!("Machine:    {}", info.machine.label());
    println!("Subsystem:  {}", info.subsystem.label());
    println!("Sections:   {}", info.sections);
    println!("Image type: {}", if info.is_dll { "DLL" } else { "EXE" });
}

fn machine_format_matches(machine: Machine, format: PeFormat) -> bool {
    matches!(
        (machine, format),
        (Machine::X86, PeFormat::Pe32)
            | (Machine::X86_64, PeFormat::Pe32Plus)
            | (Machine::Arm, PeFormat::Pe32)
            | (Machine::Arm64, PeFormat::Pe32Plus)
    )
}

fn host_can_run(machine: Machine) -> bool {
    match env::consts::ARCH {
        "x86_64" => matches!(machine, Machine::X86 | Machine::X86_64),
        "x86" => machine == Machine::X86,
        "aarch64" => machine == Machine::Arm64,
        "arm" => machine == Machine::Arm,
        _ => false,
    }
}

fn run_pe(path: &Path, arguments: &[OsString]) -> Result<ExitCode, String> {
    let info = inspect_path(path)?;

    if info.is_dll {
        return Err("this file is a DLL, not a directly launchable EXE".to_owned());
    }

    if !matches!(
        info.subsystem,
        Subsystem::WindowsGui | Subsystem::WindowsConsole
    ) {
        return Err(format!(
            "refusing to launch subsystem {}; kernel drivers, EFI programs and native images are not Windows desktop applications",
            info.subsystem.label()
        ));
    }

    if !machine_format_matches(info.machine, info.format) {
        return Err(format!(
            "PE machine {} is inconsistent with optional-header format {}",
            info.machine.label(),
            info.format.label()
        ));
    }

    if !host_can_run(info.machine) {
        return Err(format!(
            "the PE architecture {} is not supported by this host architecture ({})",
            info.machine.label(),
            env::consts::ARCH
        ));
    }

    let canonical_path = path
        .canonicalize()
        .map_err(|error| format!("cannot resolve {}: {error}", path.display()))?;

    let wine_version = Command::new("wine")
        .arg("--version")
        .output()
        .map_err(|_| {
            "Wine is not installed. Install the optional profile with: aceris-features windows-compat".to_owned()
        })?;

    if !wine_version.status.success() {
        return Err("Wine is installed but could not report its version".to_owned());
    }

    println!(
        "Launching {} ({}) through Wine; the original PE file is not converted.",
        canonical_path.display(),
        info.machine.label()
    );

    let status = Command::new("wine")
        .arg(&canonical_path)
        .args(arguments)
        .status()
        .map_err(|error| format!("failed to start Wine: {error}"))?;

    Ok(ExitCode::from(
        status.code().unwrap_or(1).clamp(0, 255) as u8
    ))
}

fn print_usage() {
    eprintln!("Aceris PE Runtime");
    eprintln!("Usage:");
    eprintln!("  aceris-exe inspect <file.exe>");
    eprintln!("  aceris-exe run <file.exe> [arguments...]");
    eprintln!();
    eprintln!("inspect reads PE metadata without executing the file.");
    eprintln!("run launches a supported Windows user-mode PE through Wine.");
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(command) = args.next() else {
        print_usage();
        return ExitCode::from(2);
    };

    let command = command.to_string_lossy();
    match command.as_ref() {
        "inspect" => {
            let Some(file) = args.next() else {
                print_usage();
                return ExitCode::from(2);
            };
            if args.next().is_some() {
                eprintln!("inspect accepts exactly one file path");
                return ExitCode::from(2);
            }

            let path = PathBuf::from(file);
            match inspect_path(&path) {
                Ok(info) => {
                    print_info(&path, &info);
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("aceris-exe: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        "run" => {
            let Some(file) = args.next() else {
                print_usage();
                return ExitCode::from(2);
            };
            let path = PathBuf::from(file);
            let arguments: Vec<OsString> = args.collect();

            match run_pe(&path, &arguments) {
                Ok(code) => code,
                Err(error) => {
                    eprintln!("aceris-exe: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        "help" | "--help" | "-h" => {
            print_usage();
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown command: {other}");
            print_usage();
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn make_pe(machine: u16, format: u16, subsystem: u16, characteristics: u16) -> Vec<u8> {
        let mut data = vec![0_u8; 512];
        data[0..2].copy_from_slice(b"MZ");
        data[0x3c..0x40].copy_from_slice(&0x80_u32.to_le_bytes());

        let pe = 0x80;
        data[pe..pe + 4].copy_from_slice(b"PE\0\0");

        let coff = pe + 4;
        data[coff..coff + 2].copy_from_slice(&machine.to_le_bytes());
        data[coff + 2..coff + 4].copy_from_slice(&3_u16.to_le_bytes());
        data[coff + 16..coff + 18].copy_from_slice(&0x00f0_u16.to_le_bytes());
        data[coff + 18..coff + 20].copy_from_slice(&characteristics.to_le_bytes());

        let optional = coff + 20;
        data[optional..optional + 2].copy_from_slice(&format.to_le_bytes());
        data[optional + 68..optional + 70].copy_from_slice(&subsystem.to_le_bytes());
        data
    }

    #[test]
    fn parses_64_bit_windows_gui_executable() {
        let info = parse_pe(&make_pe(0x8664, 0x020b, 2, 0x0002)).expect("valid PE");
        assert_eq!(info.machine, Machine::X86_64);
        assert_eq!(info.format, PeFormat::Pe32Plus);
        assert_eq!(info.subsystem, Subsystem::WindowsGui);
        assert_eq!(info.sections, 3);
        assert!(!info.is_dll);
    }

    #[test]
    fn parses_32_bit_windows_console_executable() {
        let info = parse_pe(&make_pe(0x014c, 0x010b, 3, 0x0002)).expect("valid PE");
        assert_eq!(info.machine, Machine::X86);
        assert_eq!(info.format, PeFormat::Pe32);
        assert_eq!(info.subsystem, Subsystem::WindowsConsole);
    }

    #[test]
    fn identifies_dlls_without_treating_them_as_executables() {
        let info = parse_pe(&make_pe(0x8664, 0x020b, 2, 0x2002)).expect("valid PE DLL");
        assert!(info.is_dll);
    }

    #[test]
    fn rejects_inconsistent_machine_and_optional_header_pairs() {
        assert!(!machine_format_matches(Machine::X86_64, PeFormat::Pe32));
        assert!(!machine_format_matches(Machine::X86, PeFormat::Pe32Plus));
        assert!(machine_format_matches(Machine::X86_64, PeFormat::Pe32Plus));
        assert!(machine_format_matches(Machine::X86, PeFormat::Pe32));
    }

    #[test]
    fn rejects_non_pe_files() {
        assert!(parse_pe(b"not an executable").is_err());
    }

    #[test]
    fn rejects_invalid_pe_signature() {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        data[0x80] = b'X';
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("invalid PE signature")
        );
    }

    #[test]
    fn rejects_truncated_optional_headers() {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        data.truncate(0x100);
        assert!(parse_pe(&data).unwrap_err().contains("truncated"));
    }

    #[test]
    fn rejects_unknown_optional_header_magic() {
        let data = make_pe(0x8664, 0x9999, 2, 0x0002);
        assert!(parse_pe(&data).unwrap_err().contains("unsupported PE"));
    } 
    #[test]
    fn inspect_path_reads_headers_of_large_pe_files() {
        use std::time::{SystemTime, UNIX_EPOCH};

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "aceris-pe-runtime-{}-{nonce}.exe",
            std::process::id()
        ));

        let mut file = std::fs::File::create(&path).expect("create temporary PE");
        file.write_all(&make_pe(0x8664, 0x020b, 2, 0x0002))
            .expect("write PE headers");
        file.set_len(128 * 1024 * 1024)
            .expect("extend sparse PE file");
        drop(file);

        let result = inspect_path(&path);
        std::fs::remove_file(&path).expect("remove temporary PE");

        let info = result.expect("inspect headers without loading the complete image");
        assert_eq!(info.machine, Machine::X86_64);
        assert_eq!(info.format, PeFormat::Pe32Plus);
        assert_eq!(info.subsystem, Subsystem::WindowsGui);
    }

    #[test]
    fn inspect_path_rejects_headers_outside_the_file() {
        use std::time::{SystemTime, UNIX_EPOCH};

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "aceris-pe-runtime-truncated-{}-{nonce}.exe",
            std::process::id()
        ));

        let mut bytes = make_pe(0x8664, 0x020b, 2, 0x0002);
        bytes[0x3c..0x40].copy_from_slice(&u32::MAX.to_le_bytes());
        std::fs::write(&path, bytes).expect("write truncated PE fixture");

        let result = inspect_path(&path);
        std::fs::remove_file(&path).expect("remove temporary PE");

        assert!(result.unwrap_err().contains("truncated PE file"));
    }

}
