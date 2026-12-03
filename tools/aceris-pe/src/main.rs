use std::{
    env,
    ffi::OsString,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

#[cfg(target_os = "linux")]
use std::{ffi::c_void, ptr::NonNull, slice};

#[cfg(test)]
use std::io::Cursor;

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
struct PeImport {
    library: String,
    symbols: Vec<PeImportSymbol>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PeImportSymbol {
    Name { hint: u16, name: String },
    Ordinal(u16),
}

/// Win32 DLL families accepted by the first native-runtime import policy.
/// This is a classification allowlist, not a claim that their exports are implemented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Win32ImportLibrary {
    Kernel32,
    KernelBase,
    Ntdll,
    User32,
    Gdi32,
    Advapi32,
    Ws2_32,
}

impl Win32ImportLibrary {
    fn from_import_name(name: &str) -> Result<Self, String> {
        if name.is_empty()
            || !name.is_ascii()
            || name.trim() != name
            || name.chars().any(|character| matches!(character, '/' | '\\' | ':' | '\0'))
        {
            return Err("PE import library name is not a safe DLL basename".to_owned());
        }

        let canonical = name.to_ascii_lowercase();
        match canonical.as_str() {
            "kernel32.dll" => Ok(Self::Kernel32),
            "kernelbase.dll" => Ok(Self::KernelBase),
            "ntdll.dll" => Ok(Self::Ntdll),
            "user32.dll" => Ok(Self::User32),
            "gdi32.dll" => Ok(Self::Gdi32),
            "advapi32.dll" => Ok(Self::Advapi32),
            "ws2_32.dll" => Ok(Self::Ws2_32),
            _ => Err(format!("unsupported Win32 import library: {name}")),
        }
    }

    fn canonical_name(self) -> &'static str {
        match self {
            Self::Kernel32 => "kernel32.dll",
            Self::KernelBase => "kernelbase.dll",
            Self::Ntdll => "ntdll.dll",
            Self::User32 => "user32.dll",
            Self::Gdi32 => "gdi32.dll",
            Self::Advapi32 => "advapi32.dll",
            Self::Ws2_32 => "ws2_32.dll",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PeDelayImport {
    library: String,
    symbols: Vec<PeImportSymbol>,
    module_handle_rva: Option<u32>,
    iat_rva: u32,
    bound_iat_rva: Option<u32>,
    unload_iat_rva: Option<u32>,
    timestamp: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PeRelocationKind {
    Absolute,
    HighLow,
    Dir64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PeBaseRelocation {
    page_rva: u32,
    offset: u16,
    target_rva: Option<u32>,
    kind: PeRelocationKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PeExport {
    ordinal: u32,
    names: Vec<String>,
    target: PeExportTarget,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PeExportTarget {
    Address(u32),
    Forwarder(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PeInfo {
    machine: Machine,
    format: PeFormat,
    subsystem: Subsystem,
    sections: u16,
    is_dll: bool,
    imports: Vec<PeImport>,
    delay_imports: Vec<PeDelayImport>,
    base_relocations: Vec<PeBaseRelocation>,
    image_layout: PeImageLayout,
    exports: Vec<PeExport>,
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

fn read_u64(bytes: &[u8], offset: usize) -> Result<u64, String> {
    let end = offset
        .checked_add(8)
        .ok_or_else(|| "offset overflow".to_owned())?;
    let octet = bytes
        .get(offset..end)
        .ok_or_else(|| format!("truncated PE file at offset 0x{offset:x}"))?;
    Ok(u64::from_le_bytes([
        octet[0], octet[1], octet[2], octet[3], octet[4], octet[5], octet[6], octet[7],
    ]))
}

#[derive(Debug, Clone, Copy)]
struct PeSection {
    virtual_size: u32,
    virtual_address: u32,
    raw_size: u32,
    raw_pointer: u32,
    characteristics: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PeSectionImagePlan {
    index: usize,
    virtual_address: u32,
    virtual_size: u32,
    raw_file_offset: Option<u32>,
    raw_size: u32,
    copy_size: u32,
    mapped_size: u32,
    aligned_size: u32,
    zero_fill_size: u32,
    alignment_padding_size: u32,
    readable: bool,
    writable: bool,
    executable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PeImageLayout {
    preferred_image_base: u64,
    entry_point_rva: Option<u32>,
    image_size: u32,
    headers_size: u32,
    section_alignment: u32,
    file_alignment: u32,
    sections: Vec<PeSectionImagePlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PeImageBuffer {
    bytes: Vec<u8>,
}

const MAX_PE_IMAGE_BUFFER_SIZE: usize = 512 * 1024 * 1024;

#[derive(Debug, Clone, Copy)]
struct PeDirectory {
    address: u32,
    size: u32,
}

fn pe_section_mapped_size(section: &PeSection) -> u64 {
    let virtual_size = u64::from(section.virtual_size);
    if virtual_size == 0 {
        u64::from(section.raw_size)
    } else {
        virtual_size
    }
}

fn align_up(value: u64, alignment: u64) -> Result<u64, String> {
    if alignment == 0 || !alignment.is_power_of_two() {
        return Err("invalid PE alignment".to_owned());
    }
    let mask = alignment - 1;
    value
        .checked_add(mask)
        .map(|aligned| aligned & !mask)
        .ok_or_else(|| "PE alignment overflow".to_owned())
}

fn range_end(start: u64, size: u64, label: &str) -> Result<u64, String> {
    start
        .checked_add(size)
        .ok_or_else(|| format!("{label} range overflow"))
}

fn rva_to_file_offset(
    rva: u64,
    size: u64,
    file_len: u64,
    size_of_headers: u64,
    sections: &[PeSection],
) -> Result<u64, String> {
    let end = range_end(rva, size, "RVA")?;

    if rva < size_of_headers && end <= size_of_headers && end <= file_len {
        return Ok(rva);
    }

    for section in sections {
        let section_start = u64::from(section.virtual_address);
        let raw_size = u64::from(section.raw_size);
        let virtual_size = if section.virtual_size == 0 {
            raw_size
        } else {
            u64::from(section.virtual_size)
        };
        let file_backed_size = raw_size.min(virtual_size);
        let Some(section_end) = section_start.checked_add(file_backed_size) else {
            continue;
        };

        if rva < section_start || end > section_end {
            continue;
        }

        let delta = rva - section_start;
        let file_offset = u64::from(section.raw_pointer)
            .checked_add(delta)
            .ok_or_else(|| "RVA-to-file offset overflow".to_owned())?;
        let file_end = range_end(file_offset, size, "mapped RVA file")?;
        if file_end > file_len {
            return Err("RVA maps beyond the end of the file".to_owned());
        }
        return Ok(file_offset);
    }

    Err("RVA is not backed by file data".to_owned())
}

fn validate_directory(
    index: usize,
    directory: PeDirectory,
    file_len: u64,
    size_of_headers: u64,
    sections: &[PeSection],
) -> Result<(), String> {
    let address = u64::from(directory.address);
    let size = u64::from(directory.size);

    if index == 4 {
        // IMAGE_DIRECTORY_ENTRY_SECURITY is a file offset, not an RVA.
        if size == 0 {
            return if address == 0 {
                Ok(())
            } else {
                Err("certificate directory has an address but no size".to_owned())
            };
        }
        let end = range_end(address, size, "certificate directory")?;
        if address < size_of_headers || end > file_len {
            return Err("certificate directory is outside the file or overlaps headers".to_owned());
        }
        return Ok(());
    }

    if size == 0 {
        if address == 0 {
            return Ok(());
        }
        if index == 8 {
            // IMAGE_DIRECTORY_ENTRY_GLOBALPTR is a single RVA and has no size.
            return rva_to_file_offset(address, 4, file_len, size_of_headers, sections)
                .map(|_| ())
                .map_err(|_| "global pointer directory is not backed by section data".to_owned());
        }
        return Err(format!("data directory {index} has an address but no size"));
    }

    let end = range_end(address, size, "data directory")?;
    if address < size_of_headers && end <= size_of_headers && end <= file_len {
        return Ok(());
    }

    rva_to_file_offset(address, size, file_len, size_of_headers, sections)
        .map(|_| ())
        .map_err(|error| format!("data directory {index}: {error}"))
}

fn rva_file_range(
    rva: u64,
    file_len: u64,
    size_of_headers: u64,
    sections: &[PeSection],
) -> Result<(u64, u64), String> {
    if rva < size_of_headers && rva < file_len {
        return Ok((rva, (size_of_headers - rva).min(file_len - rva)));
    }

    for section in sections {
        let start = u64::from(section.virtual_address);
        let raw_size = u64::from(section.raw_size);
        let virtual_size = if section.virtual_size == 0 {
            raw_size
        } else {
            u64::from(section.virtual_size)
        };
        let backed_size = raw_size.min(virtual_size);
        let end = range_end(start, backed_size, "section file-backed")?;
        if rva >= start && rva < end {
            let offset = u64::from(section.raw_pointer)
                .checked_add(rva - start)
                .ok_or_else(|| "RVA-to-file offset overflow".to_owned())?;
            if offset >= file_len {
                return Err("RVA maps beyond the end of the file".to_owned());
            }
            return Ok((offset, (end - rva).min(file_len - offset)));
        }
    }

    Err("RVA is not backed by file data".to_owned())
}

fn read_rva_bytes<R: Read + Seek>(
    reader: &mut R,
    rva: u64,
    size: usize,
    file_len: u64,
    size_of_headers: u64,
    sections: &[PeSection],
) -> Result<Vec<u8>, String> {
    let offset = rva_to_file_offset(
        rva,
        u64::try_from(size).map_err(|_| "RVA read size is out of range".to_owned())?,
        file_len,
        size_of_headers,
        sections,
    )?;
    read_file_range(reader, file_len, offset, size)
}

fn read_rva_c_string<R: Read + Seek>(
    reader: &mut R,
    rva: u64,
    file_len: u64,
    size_of_headers: u64,
    sections: &[PeSection],
) -> Result<String, String> {
    const MAX_STRING_LENGTH: usize = 4096;
    const CHUNK_SIZE: usize = 64;

    let mut value = Vec::new();
    let mut current_rva = rva;

    while value.len() < MAX_STRING_LENGTH {
        let (file_offset, available) =
            rva_file_range(current_rva, file_len, size_of_headers, sections)?;
        let remaining = MAX_STRING_LENGTH - value.len();
        let chunk_length = available.min(CHUNK_SIZE as u64).min(remaining as u64) as usize;
        if chunk_length == 0 {
            return Err("empty file-backed range while reading PE string".to_owned());
        }

        let chunk = read_file_range(reader, file_len, file_offset, chunk_length)?;
        if let Some(null_index) = chunk.iter().position(|byte| *byte == 0) {
            value.extend_from_slice(&chunk[..null_index]);
            if value.is_empty() {
                return Err("PE string is empty".to_owned());
            }
            if !value.is_ascii() {
                return Err("PE string is not ASCII".to_owned());
            }
            return String::from_utf8(value).map_err(|_| "PE string is not valid UTF-8".to_owned());
        }

        value.extend_from_slice(&chunk);
        current_rva = current_rva
            .checked_add(chunk_length as u64)
            .ok_or_else(|| "PE string RVA overflow".to_owned())?;
    }

    Err("PE string exceeds the 4096-byte safety limit".to_owned())
}

fn read_rva_c_string_bounded<R: Read + Seek>(
    reader: &mut R,
    rva: u64,
    rva_end: u64,
    file_len: u64,
    size_of_headers: u64,
    sections: &[PeSection],
) -> Result<String, String> {
    const MAX_STRING_LENGTH: usize = 4096;
    const CHUNK_SIZE: usize = 64;

    if rva >= rva_end {
        return Err("PE forwarder string starts outside the export directory".to_owned());
    }

    let maximum_length = usize::try_from((rva_end - rva).min(MAX_STRING_LENGTH as u64))
        .map_err(|_| "PE forwarder string length is out of range".to_owned())?;
    let mut value = Vec::new();
    let mut current_rva = rva;

    while value.len() < maximum_length {
        let (file_offset, available) =
            rva_file_range(current_rva, file_len, size_of_headers, sections)?;
        let remaining = maximum_length - value.len();
        let chunk_length = available.min(CHUNK_SIZE as u64).min(remaining as u64) as usize;
        if chunk_length == 0 {
            return Err("empty file-backed range while reading PE forwarder".to_owned());
        }

        let chunk = read_file_range(reader, file_len, file_offset, chunk_length)?;
        if let Some(null_index) = chunk.iter().position(|byte| *byte == 0) {
            value.extend_from_slice(&chunk[..null_index]);
            if value.is_empty() || !value.is_ascii() {
                return Err("PE forwarder string is empty or non-ASCII".to_owned());
            }
            return String::from_utf8(value)
                .map_err(|_| "PE forwarder string is not valid UTF-8".to_owned());
        }

        value.extend_from_slice(&chunk);
        current_rva = current_rva
            .checked_add(chunk_length as u64)
            .ok_or_else(|| "PE forwarder RVA overflow".to_owned())?;
    }

    Err(
        "PE forwarder string is not terminated inside the export directory or exceeds 4096 bytes"
            .to_owned(),
    )
}

fn rva_is_in_virtual_section(rva: u64, size: u64, sections: &[PeSection]) -> bool {
    let Some(requested_end) = rva.checked_add(size) else {
        return false;
    };

    sections.iter().any(|section| {
        let start = u64::from(section.virtual_address);
        let length = pe_section_mapped_size(section);
        let Some(end) = start.checked_add(length) else {
            return false;
        };
        rva >= start && requested_end <= end
    })
}

fn parse_exports<R: Read + Seek>(
    reader: &mut R,
    directory: Option<PeDirectory>,
    file_len: u64,
    size_of_headers: u64,
    size_of_image: u64,
    sections: &[PeSection],
) -> Result<Vec<PeExport>, String> {
    const EXPORT_DIRECTORY_SIZE: usize = 40;
    const MAX_EXPORTS: usize = 65_536;
    const MAX_TOTAL_EXPORT_NAME_BYTES: usize = 8 * 1024 * 1024;

    let Some(directory) = directory else {
        return Ok(Vec::new());
    };
    if directory.address == 0 && directory.size == 0 {
        return Ok(Vec::new());
    }
    if directory.address == 0 || directory.size == 0 {
        return Err("PE export directory has an incomplete address/size pair".to_owned());
    }
    if directory.size < EXPORT_DIRECTORY_SIZE as u32 {
        return Err("PE export directory is smaller than IMAGE_EXPORT_DIRECTORY".to_owned());
    }

    let export_start = u64::from(directory.address);
    let export_end = range_end(
        export_start,
        u64::from(directory.size),
        "PE export directory",
    )?;
    if export_end > size_of_image {
        return Err("PE export directory extends beyond SizeOfImage".to_owned());
    }
    let header = read_rva_bytes(
        reader,
        export_start,
        EXPORT_DIRECTORY_SIZE,
        file_len,
        size_of_headers,
        sections,
    )?;

    let dll_name_rva = u64::from(read_u32(&header, 12)?);
    let ordinal_base = read_u32(&header, 16)?;
    let function_count = usize::try_from(read_u32(&header, 20)?)
        .map_err(|_| "PE export function count is out of range".to_owned())?;
    let name_count = usize::try_from(read_u32(&header, 24)?)
        .map_err(|_| "PE export name count is out of range".to_owned())?;
    let functions_rva = u64::from(read_u32(&header, 28)?);
    let names_rva = u64::from(read_u32(&header, 32)?);
    let ordinals_rva = u64::from(read_u32(&header, 36)?);

    if function_count > MAX_EXPORTS || name_count > MAX_EXPORTS {
        return Err("PE export table exceeds the 16384-entry safety limit".to_owned());
    }
    if function_count > 0 && functions_rva == 0 {
        return Err("PE export address table is missing".to_owned());
    }
    if name_count > 0 && (names_rva == 0 || ordinals_rva == 0) {
        return Err("PE export name or ordinal table is missing".to_owned());
    }

    if dll_name_rva == 0 {
        return Err("PE export directory has no module-name RVA".to_owned());
    }
    let _dll_name = read_rva_c_string(reader, dll_name_rva, file_len, size_of_headers, sections)?;

    let function_bytes = function_count
        .checked_mul(4)
        .ok_or_else(|| "PE export address table size overflow".to_owned())?;
    let name_bytes = name_count
        .checked_mul(4)
        .ok_or_else(|| "PE export name pointer table size overflow".to_owned())?;
    let ordinal_bytes = name_count
        .checked_mul(2)
        .ok_or_else(|| "PE export ordinal table size overflow".to_owned())?;

    let functions = if function_count == 0 {
        Vec::new()
    } else {
        read_rva_bytes(
            reader,
            functions_rva,
            function_bytes,
            file_len,
            size_of_headers,
            sections,
        )?
    };
    let name_pointers = if name_count == 0 {
        Vec::new()
    } else {
        read_rva_bytes(
            reader,
            names_rva,
            name_bytes,
            file_len,
            size_of_headers,
            sections,
        )?
    };
    let name_ordinals = if name_count == 0 {
        Vec::new()
    } else {
        read_rva_bytes(
            reader,
            ordinals_rva,
            ordinal_bytes,
            file_len,
            size_of_headers,
            sections,
        )?
    };

    let mut names_by_index = vec![Vec::<String>::new(); function_count];
    let mut total_name_bytes = 0_usize;
    for index in 0..name_count {
        let name_rva = u64::from(read_u32(&name_pointers, index * 4)?);
        if name_rva == 0 {
            return Err(format!("PE export name {index} has a null RVA"));
        }
        let ordinal_index = usize::from(read_u16(&name_ordinals, index * 2)?);
        if ordinal_index >= function_count {
            return Err(format!(
                "PE export name {index} references invalid function index {ordinal_index}"
            ));
        }
        let name = read_rva_c_string(reader, name_rva, file_len, size_of_headers, sections)?;
        total_name_bytes = total_name_bytes
            .checked_add(name.len())
            .ok_or_else(|| "PE export name byte count overflow".to_owned())?;
        if total_name_bytes > MAX_TOTAL_EXPORT_NAME_BYTES {
            return Err("PE export names exceed the 8 MiB safety limit".to_owned());
        }
        names_by_index[ordinal_index].push(name);
    }

    let mut exports = Vec::with_capacity(function_count);
    for (index, export_names) in names_by_index.iter_mut().enumerate() {
        let function_rva = u64::from(read_u32(&functions, index * 4)?);
        if function_rva == 0 {
            continue;
        }

        let ordinal = ordinal_base
            .checked_add(index as u32)
            .ok_or_else(|| "PE export ordinal overflow".to_owned())?;
        let target = if function_rva >= export_start && function_rva < export_end {
            let forwarder = read_rva_c_string_bounded(
                reader,
                function_rva,
                export_end,
                file_len,
                size_of_headers,
                sections,
            )?;
            let Some((module, symbol)) = forwarder.split_once('.') else {
                return Err(format!(
                    "PE export ordinal {ordinal} has an invalid forwarder string"
                ));
            };
            if module.is_empty() || symbol.is_empty() {
                return Err(format!(
                    "PE export ordinal {ordinal} has an incomplete forwarder string"
                ));
            }
            PeExportTarget::Forwarder(forwarder)
        } else {
            if function_rva >= size_of_image
                || (function_rva >= size_of_headers
                    && !rva_is_in_virtual_section(function_rva, 1, sections))
            {
                return Err(format!(
                    "PE export ordinal {ordinal} points outside a mapped image section"
                ));
            }
            PeExportTarget::Address(function_rva as u32)
        };

        exports.push(PeExport {
            ordinal,
            names: std::mem::take(export_names),
            target,
        });
    }

    Ok(exports)
}

fn parse_import_thunks<R: Read + Seek>(
    reader: &mut R,
    lookup_rva: u64,
    format: PeFormat,
    file_len: u64,
    size_of_headers: u64,
    sections: &[PeSection],
) -> Result<Vec<PeImportSymbol>, String> {
    const MAX_SYMBOLS_PER_LIBRARY: u64 = 65_536;

    let width = match format {
        PeFormat::Pe32 => 4_u64,
        PeFormat::Pe32Plus => 8_u64,
    };
    let ordinal_flag = match format {
        PeFormat::Pe32 => 0x8000_0000_u64,
        PeFormat::Pe32Plus => 0x8000_0000_0000_0000_u64,
    };
    let mut symbols = Vec::new();

    for index in 0..MAX_SYMBOLS_PER_LIBRARY {
        let slot_rva = lookup_rva
            .checked_add(
                index
                    .checked_mul(width)
                    .ok_or_else(|| "PE thunk index overflow".to_owned())?,
            )
            .ok_or_else(|| "PE thunk RVA overflow".to_owned())?;
        let slot = read_rva_bytes(
            reader,
            slot_rva,
            width as usize,
            file_len,
            size_of_headers,
            sections,
        )?;
        let value = match format {
            PeFormat::Pe32 => u64::from(read_u32(&slot, 0)?),
            PeFormat::Pe32Plus => read_u64(&slot, 0)?,
        };

        if value == 0 {
            return Ok(symbols);
        }

        if value & ordinal_flag != 0 {
            if value & !(ordinal_flag | 0xffff) != 0 {
                return Err("PE ordinal import has nonzero reserved bits".to_owned());
            }
            symbols.push(PeImportSymbol::Ordinal((value & 0xffff) as u16));
            continue;
        }

        if value > u64::from(u32::MAX) {
            return Err("PE import-by-name RVA exceeds the PE address range".to_owned());
        }
        let import_name_rva = value
            .checked_add(2)
            .ok_or_else(|| "PE import-name RVA overflow".to_owned())?;
        let hint_bytes = read_rva_bytes(reader, value, 2, file_len, size_of_headers, sections)?;
        let hint = read_u16(&hint_bytes, 0)?;
        let name = read_rva_c_string(reader, import_name_rva, file_len, size_of_headers, sections)?;
        symbols.push(PeImportSymbol::Name { hint, name });
    }

    Err("PE import lookup table exceeds the 65536-symbol safety limit".to_owned())
}

fn parse_imports<R: Read + Seek>(
    reader: &mut R,
    directory: Option<PeDirectory>,
    format: PeFormat,
    file_len: u64,
    size_of_headers: u64,
    sections: &[PeSection],
) -> Result<Vec<PeImport>, String> {
    const DESCRIPTOR_SIZE: usize = 20;
    const MAX_IMPORT_DESCRIPTORS: u64 = 4096;
    const MAX_TOTAL_IMPORTS: usize = 262_144;

    let Some(directory) = directory else {
        return Ok(Vec::new());
    };
    if directory.address == 0 && directory.size == 0 {
        return Ok(Vec::new());
    }
    if directory.address == 0 || directory.size == 0 {
        return Err("PE import directory has an incomplete address/size pair".to_owned());
    }
    if directory.size as usize % DESCRIPTOR_SIZE != 0 {
        return Err("PE import directory size is not a multiple of its descriptor size".to_owned());
    }

    let descriptor_count = u64::from(directory.size) / DESCRIPTOR_SIZE as u64;
    if descriptor_count > MAX_IMPORT_DESCRIPTORS {
        return Err("PE import directory exceeds the 4096-descriptor safety limit".to_owned());
    }

    let mut imports = Vec::new();
    let mut total_symbols = 0_usize;
    let mut terminated = false;

    for index in 0..descriptor_count {
        let descriptor_rva = u64::from(directory.address)
            .checked_add(index * DESCRIPTOR_SIZE as u64)
            .ok_or_else(|| "PE import descriptor RVA overflow".to_owned())?;
        let descriptor = read_rva_bytes(
            reader,
            descriptor_rva,
            DESCRIPTOR_SIZE,
            file_len,
            size_of_headers,
            sections,
        )?;

        let original_first_thunk = read_u32(&descriptor, 0)?;
        let time_date_stamp = read_u32(&descriptor, 4)?;
        let forwarder_chain = read_u32(&descriptor, 8)?;
        let name_rva = read_u32(&descriptor, 12)?;
        let first_thunk = read_u32(&descriptor, 16)?;

        if original_first_thunk == 0
            && time_date_stamp == 0
            && forwarder_chain == 0
            && name_rva == 0
            && first_thunk == 0
        {
            terminated = true;
            break;
        }

        if name_rva == 0 || first_thunk == 0 {
            return Err(format!(
                "PE import descriptor {index} has a missing name or IAT RVA"
            ));
        }

        let library = read_rva_c_string(
            reader,
            u64::from(name_rva),
            file_len,
            size_of_headers,
            sections,
        )?;
        let lookup_rva = if original_first_thunk == 0 {
            first_thunk
        } else {
            original_first_thunk
        };
        let symbols = parse_import_thunks(
            reader,
            u64::from(lookup_rva),
            format,
            file_len,
            size_of_headers,
            sections,
        )?;

        total_symbols = total_symbols
            .checked_add(symbols.len())
            .ok_or_else(|| "PE import count overflow".to_owned())?;
        if total_symbols > MAX_TOTAL_IMPORTS {
            return Err("PE imports exceed the 262144-symbol safety limit".to_owned());
        }
        imports.push(PeImport { library, symbols });
    }

    if !terminated {
        return Err("PE import descriptor table has no null terminator".to_owned());
    }

    Ok(imports)
}

fn delay_address_to_rva(value: u32, image_base: u64) -> Result<u32, String> {
    if value == 0 {
        return Ok(0);
    }
    let address = u64::from(value);
    let rva = address
        .checked_sub(image_base)
        .ok_or_else(|| "legacy PE delay-import VA is below ImageBase".to_owned())?;
    u32::try_from(rva)
        .map_err(|_| "legacy PE delay-import VA cannot be represented as an RVA".to_owned())
}

fn parse_delay_imports<R: Read + Seek>(
    reader: &mut R,
    directory: Option<PeDirectory>,
    format: PeFormat,
    image_base: u64,
    file_len: u64,
    size_of_headers: u64,
    sections: &[PeSection],
) -> Result<Vec<PeDelayImport>, String> {
    const DESCRIPTOR_SIZE: usize = 32;
    const MAX_DELAY_IMPORT_DESCRIPTORS: u64 = 4096;
    const MAX_TOTAL_DELAY_IMPORTS: usize = 262_144;

    let Some(directory) = directory else {
        return Ok(Vec::new());
    };
    if directory.address == 0 && directory.size == 0 {
        return Ok(Vec::new());
    }
    if directory.address == 0 || directory.size == 0 {
        return Err("PE delay-import directory has an incomplete address/size pair".to_owned());
    }
    if directory.size as usize % DESCRIPTOR_SIZE != 0 {
        return Err(
            "PE delay-import directory size is not a multiple of its descriptor size".to_owned(),
        );
    }

    let descriptor_count = u64::from(directory.size) / DESCRIPTOR_SIZE as u64;
    if descriptor_count > MAX_DELAY_IMPORT_DESCRIPTORS {
        return Err(
            "PE delay-import directory exceeds the 4096-descriptor safety limit".to_owned(),
        );
    }

    let pointer_width = match format {
        PeFormat::Pe32 => 4_u64,
        PeFormat::Pe32Plus => 8_u64,
    };
    let mut delay_imports = Vec::new();
    let mut total_symbols = 0_usize;
    let mut terminated = false;

    for index in 0..descriptor_count {
        let descriptor_rva = u64::from(directory.address)
            .checked_add(index * DESCRIPTOR_SIZE as u64)
            .ok_or_else(|| "PE delay-import descriptor RVA overflow".to_owned())?;
        let descriptor = read_rva_bytes(
            reader,
            descriptor_rva,
            DESCRIPTOR_SIZE,
            file_len,
            size_of_headers,
            sections,
        )?;

        let attributes = read_u32(&descriptor, 0)?;
        let mut fields = [0_u32; 7];
        for (field_index, field) in fields.iter_mut().enumerate() {
            *field = read_u32(&descriptor, 4 + field_index * 4)?;
        }
        let timestamp = read_u32(&descriptor, 28)?;

        if attributes == 0 && fields.iter().all(|field| *field == 0) && timestamp == 0 {
            terminated = true;
            break;
        }
        if attributes & !1 != 0 {
            return Err(format!(
                "PE delay-import descriptor {index} sets reserved attribute bits"
            ));
        }

        let rva_based = attributes & 1 != 0;
        if !rva_based {
            for field in fields.iter_mut().take(6) {
                *field = delay_address_to_rva(*field, image_base)
                    .map_err(|error| format!("PE delay-import descriptor {index}: {error}"))?;
            }
        }

        let [
            name_rva,
            module_handle_rva,
            iat_rva,
            int_rva,
            bound_iat_rva,
            unload_iat_rva,
            _,
        ] = fields;
        if name_rva == 0 || iat_rva == 0 || int_rva == 0 {
            return Err(format!(
                "PE delay-import descriptor {index} has a missing DLL name, IAT, or INT RVA"
            ));
        }

        let library = read_rva_c_string(
            reader,
            u64::from(name_rva),
            file_len,
            size_of_headers,
            sections,
        )?;
        let symbols = parse_import_thunks(
            reader,
            u64::from(int_rva),
            format,
            file_len,
            size_of_headers,
            sections,
        )?;

        let thunk_count = u64::try_from(symbols.len())
            .map_err(|_| "PE delay-import symbol count is out of range".to_owned())?
            .checked_add(1)
            .ok_or_else(|| "PE delay-import thunk count overflow".to_owned())?;
        let table_size = thunk_count
            .checked_mul(pointer_width)
            .ok_or_else(|| "PE delay-import thunk table size overflow".to_owned())?;

        for (label, rva) in [
            ("IAT", Some(iat_rva)),
            (
                "module handle",
                (module_handle_rva != 0).then_some(module_handle_rva),
            ),
            ("bound IAT", (bound_iat_rva != 0).then_some(bound_iat_rva)),
            (
                "unload IAT",
                (unload_iat_rva != 0).then_some(unload_iat_rva),
            ),
        ] {
            if let Some(rva) = rva {
                let size = if label == "module handle" {
                    pointer_width
                } else {
                    table_size
                };
                rva_to_file_offset(u64::from(rva), size, file_len, size_of_headers, sections)
                    .map_err(|error| format!("PE delay-import {label} is invalid: {error}"))?;
            }
        }

        total_symbols = total_symbols
            .checked_add(symbols.len())
            .ok_or_else(|| "PE delay-import count overflow".to_owned())?;
        if total_symbols > MAX_TOTAL_DELAY_IMPORTS {
            return Err("PE delay imports exceed the 262144-symbol safety limit".to_owned());
        }

        delay_imports.push(PeDelayImport {
            library,
            symbols,
            module_handle_rva: (module_handle_rva != 0).then_some(module_handle_rva),
            iat_rva,
            bound_iat_rva: (bound_iat_rva != 0).then_some(bound_iat_rva),
            unload_iat_rva: (unload_iat_rva != 0).then_some(unload_iat_rva),
            timestamp,
        });
    }

    if !terminated {
        return Err("PE delay-import descriptor table has no null terminator".to_owned());
    }

    Ok(delay_imports)
}

fn rva_is_mapped_image_range(
    rva: u64,
    size: u64,
    size_of_image: u64,
    size_of_headers: u64,
    sections: &[PeSection],
) -> bool {
    let Some(end) = rva.checked_add(size) else {
        return false;
    };
    if end > size_of_image {
        return false;
    }
    if rva < size_of_headers {
        return end <= size_of_headers;
    }

    sections.iter().any(|section| {
        let start = u64::from(section.virtual_address);
        let length = pe_section_mapped_size(section);
        let Some(section_end) = start.checked_add(length) else {
            return false;
        };
        rva >= start && end <= section_end
    })
}

fn parse_base_relocations<R: Read + Seek>(
    reader: &mut R,
    directory: Option<PeDirectory>,
    machine_format: (Machine, PeFormat),
    size_of_image: u64,
    size_of_headers: u64,
    file_len: u64,
    sections: &[PeSection],
) -> Result<Vec<PeBaseRelocation>, String> {
    const BLOCK_HEADER_SIZE: usize = 8;
    const PAGE_SIZE: u64 = 0x1000;
    const MAX_RELOCATION_ENTRIES: usize = 1_048_576;
    const MAX_RELOCATION_BLOCKS: usize = 65_536;
    const MAX_RELOCATION_DIRECTORY_SIZE: u32 = 4 * 1024 * 1024;

    let (machine, format) = machine_format;
    let Some(directory) = directory else {
        return Ok(Vec::new());
    };
    if directory.address == 0 && directory.size == 0 {
        return Ok(Vec::new());
    }
    if directory.address == 0 || directory.size == 0 {
        return Err("PE base-relocation directory has an incomplete address/size pair".to_owned());
    }
    if directory.address % 4 != 0 {
        return Err("PE base-relocation directory RVA is not DWORD-aligned".to_owned());
    }
    if directory.size % 4 != 0 {
        return Err("PE base-relocation directory size is not DWORD-aligned".to_owned());
    }
    if directory.size > MAX_RELOCATION_DIRECTORY_SIZE {
        return Err("PE base-relocation directory exceeds the 4 MiB safety limit".to_owned());
    }

    let mut consumed = 0_u64;
    let directory_size = u64::from(directory.size);
    let mut block_count = 0_usize;
    let mut relocations = Vec::new();

    while consumed < directory_size {
        block_count = block_count
            .checked_add(1)
            .ok_or_else(|| "PE base-relocation block count overflow".to_owned())?;
        if block_count > MAX_RELOCATION_BLOCKS {
            return Err(
                "PE base-relocation directory exceeds the 65536-block safety limit".to_owned(),
            );
        }
        let remaining = directory_size - consumed;
        if remaining < BLOCK_HEADER_SIZE as u64 {
            return Err("PE base-relocation directory ends inside a block header".to_owned());
        }

        let block_rva = u64::from(directory.address)
            .checked_add(consumed)
            .ok_or_else(|| "PE base-relocation block RVA overflow".to_owned())?;
        let header = read_rva_bytes(
            reader,
            block_rva,
            BLOCK_HEADER_SIZE,
            file_len,
            size_of_headers,
            sections,
        )?;
        let page_rva = read_u32(&header, 0)?;
        let block_size = read_u32(&header, 4)?;
        let block_size_u64 = u64::from(block_size);

        if block_size < BLOCK_HEADER_SIZE as u32 {
            return Err("PE base-relocation block is smaller than its header".to_owned());
        }
        if block_size % 4 != 0 {
            return Err("PE base-relocation block size is not DWORD-aligned".to_owned());
        }
        if block_size_u64 > remaining {
            return Err("PE base-relocation block exceeds its directory".to_owned());
        }
        if u64::from(page_rva) % PAGE_SIZE != 0 {
            return Err("PE base-relocation block PageRVA is not 4 KiB-aligned".to_owned());
        }
        if u64::from(page_rva) >= size_of_image {
            return Err("PE base-relocation block PageRVA is outside SizeOfImage".to_owned());
        }

        let entry_count = (block_size as usize - BLOCK_HEADER_SIZE) / 2;
        if relocations.len().saturating_add(entry_count) > MAX_RELOCATION_ENTRIES {
            return Err("PE base relocations exceed the 1048576-entry safety limit".to_owned());
        }
        let block_bytes = read_rva_bytes(
            reader,
            block_rva,
            usize::try_from(block_size)
                .map_err(|_| "PE base-relocation block size is out of range".to_owned())?,
            file_len,
            size_of_headers,
            sections,
        )?;

        for index in 0..entry_count {
            let raw = read_u16(&block_bytes, BLOCK_HEADER_SIZE + index * 2)?;
            let relocation_type = raw >> 12;
            let offset = raw & 0x0fff;

            let (kind, target_rva) = match relocation_type {
                0 => (PeRelocationKind::Absolute, None),
                3 if format == PeFormat::Pe32 && machine == Machine::X86 => {
                    let target = u64::from(page_rva)
                        .checked_add(u64::from(offset))
                        .ok_or_else(|| "PE HIGHLOW relocation target overflow".to_owned())?;
                    if !rva_is_mapped_image_range(
                        target,
                        4,
                        size_of_image,
                        size_of_headers,
                        sections,
                    ) {
                        return Err(format!(
                            "PE HIGHLOW relocation target at RVA 0x{target:x} is outside mapped image data"
                        ));
                    }
                    (
                        PeRelocationKind::HighLow,
                        Some(u32::try_from(target).map_err(|_| {
                            "PE HIGHLOW relocation target is out of range".to_owned()
                        })?),
                    )
                }
                10 if format == PeFormat::Pe32Plus && machine == Machine::X86_64 => {
                    let target = u64::from(page_rva)
                        .checked_add(u64::from(offset))
                        .ok_or_else(|| "PE DIR64 relocation target overflow".to_owned())?;
                    if !rva_is_mapped_image_range(
                        target,
                        8,
                        size_of_image,
                        size_of_headers,
                        sections,
                    ) {
                        return Err(format!(
                            "PE DIR64 relocation target at RVA 0x{target:x} is outside mapped image data"
                        ));
                    }
                    (
                        PeRelocationKind::Dir64,
                        Some(u32::try_from(target).map_err(|_| {
                            "PE DIR64 relocation target is out of range".to_owned()
                        })?),
                    )
                }
                other => {
                    return Err(format!(
                        "unsupported PE base-relocation type {other} for {} {}",
                        machine.label(),
                        format.label()
                    ));
                }
            };

            relocations.push(PeBaseRelocation {
                page_rva,
                offset,
                target_rva,
                kind,
            });
        }

        consumed = consumed
            .checked_add(block_size_u64)
            .ok_or_else(|| "PE base-relocation directory size overflow".to_owned())?;
    }

    if consumed != directory_size {
        return Err("PE base-relocation directory size does not match its blocks".to_owned());
    }

    Ok(relocations)
}

fn build_image_layout(
    preferred_image_base: u64,
    entry_point_rva: u64,
    image_size: u64,
    headers_size: u64,
    section_alignment: u64,
    file_alignment: u64,
    sections: &[PeSection],
) -> Result<PeImageLayout, String> {
    if image_size == 0
        || headers_size == 0
        || headers_size > image_size
        || section_alignment == 0
        || file_alignment == 0
    {
        return Err("PE image layout contains invalid global dimensions".to_owned());
    }
    if entry_point_rva >= image_size && entry_point_rva != 0 {
        return Err("PE image entry point is outside SizeOfImage".to_owned());
    }

    let mut section_plans = Vec::with_capacity(sections.len());
    for (index, section) in sections.iter().enumerate() {
        let raw_size = u64::from(section.raw_size);
        let mapped_size = pe_section_mapped_size(section);
        let copy_size = raw_size.min(mapped_size);
        let aligned_size = align_up(mapped_size, section_alignment)?;
        let section_end = range_end(
            u64::from(section.virtual_address),
            aligned_size,
            "planned section mapping",
        )?;
        if section_end > image_size {
            return Err(format!("section {index} mapping exceeds SizeOfImage"));
        }

        let readable = section.characteristics & 0x4000_0000 != 0;
        let writable = section.characteristics & 0x8000_0000 != 0;
        let executable = section.characteristics & 0x2000_0000 != 0;
        if writable && executable && mapped_size > 0 {
            return Err(format!(
                "section {index} requests writable and executable memory, violating W^X"
            ));
        }

        let zero_fill_size = mapped_size
            .checked_sub(copy_size)
            .ok_or_else(|| format!("section {index} copy size exceeds virtual mapping"))?;
        let alignment_padding_size = aligned_size
            .checked_sub(mapped_size)
            .ok_or_else(|| format!("section {index} virtual size exceeds aligned mapping"))?;

        section_plans.push(PeSectionImagePlan {
            index,
            virtual_address: section.virtual_address,
            virtual_size: section.virtual_size,
            raw_file_offset: (copy_size > 0).then_some(section.raw_pointer),
            raw_size: section.raw_size,
            copy_size: u32::try_from(copy_size)
                .map_err(|_| format!("section {index} copy size is out of range"))?,
            mapped_size: u32::try_from(mapped_size)
                .map_err(|_| format!("section {index} mapped size is out of range"))?,
            aligned_size: u32::try_from(aligned_size)
                .map_err(|_| format!("section {index} aligned size is out of range"))?,
            zero_fill_size: u32::try_from(zero_fill_size)
                .map_err(|_| format!("section {index} zero-fill size is out of range"))?,
            alignment_padding_size: u32::try_from(alignment_padding_size)
                .map_err(|_| format!("section {index} alignment padding is out of range"))?,
            readable,
            writable,
            executable,
        });
    }

    Ok(PeImageLayout {
        preferred_image_base,
        entry_point_rva: (entry_point_rva != 0)
            .then(|| u32::try_from(entry_point_rva))
            .transpose()
            .map_err(|_| "PE entry point RVA is out of range".to_owned())?,
        image_size: u32::try_from(image_size)
            .map_err(|_| "PE image size is out of range".to_owned())?,
        headers_size: u32::try_from(headers_size)
            .map_err(|_| "PE headers size is out of range".to_owned())?,
        section_alignment: u32::try_from(section_alignment)
            .map_err(|_| "PE section alignment is out of range".to_owned())?,
        file_alignment: u32::try_from(file_alignment)
            .map_err(|_| "PE file alignment is out of range".to_owned())?,
        sections: section_plans,
    })
}

fn parse_pe_reader<R: Read + Seek>(reader: &mut R, file_len: u64) -> Result<PeInfo, String> {
    let dos_header = read_file_range(reader, file_len, 0, 64)?;
    if dos_header.get(0..2) != Some(b"MZ") {
        return Err("not a Windows PE file: missing DOS MZ signature".to_owned());
    }

    let pe_offset = u64::from(read_u32(&dos_header, 0x3c)?);
    if pe_offset < 64 {
        return Err("PE header overlaps the DOS header".to_owned());
    }
    let signature = read_file_range(reader, file_len, pe_offset, 4)?;
    if signature.as_slice() != b"PE\0\0" {
        return Err("invalid PE signature".to_owned());
    }

    let coff_offset = range_end(pe_offset, 4, "COFF header")?;
    let coff = read_file_range(reader, file_len, coff_offset, 20)?;
    let machine = Machine::from_raw(read_u16(&coff, 0)?);
    let section_count = read_u16(&coff, 2)?;
    let optional_size = usize::from(read_u16(&coff, 16)?);
    let characteristics = read_u16(&coff, 18)?;

    if section_count == 0 || section_count > 96 {
        return Err(format!("invalid PE section count: {section_count}"));
    }

    let optional_offset = range_end(coff_offset, 20, "optional header")?;
    let optional = read_file_range(reader, file_len, optional_offset, optional_size)?;
    let magic = read_u16(&optional, 0)?;
    let (format, minimum_size, directory_count_offset, directory_table_offset) = match magic {
        0x010b => (PeFormat::Pe32, 96_usize, 92_usize, 96_usize),
        0x020b => (PeFormat::Pe32Plus, 112_usize, 108_usize, 112_usize),
        other => {
            return Err(format!(
                "unsupported PE optional-header magic: 0x{other:04x}"
            ));
        }
    };
    if optional_size < minimum_size {
        return Err(format!(
            "truncated or incomplete {} optional header",
            format.label()
        ));
    }
    if !machine_format_matches(machine, format) {
        return Err(format!(
            "PE machine {} is inconsistent with optional-header format {}",
            machine.label(),
            format.label()
        ));
    }
    let image_base = match format {
        PeFormat::Pe32 => u64::from(read_u32(&optional, 28)?),
        PeFormat::Pe32Plus => read_u64(&optional, 24)?,
    };

    let number_of_directories = usize::try_from(read_u32(&optional, directory_count_offset)?)
        .map_err(|_| "invalid PE data-directory count".to_owned())?;
    if number_of_directories > 16 {
        return Err(format!(
            "unsupported PE data-directory count: {number_of_directories}"
        ));
    }
    let directory_bytes = number_of_directories
        .checked_mul(8)
        .ok_or_else(|| "PE data-directory table size overflow".to_owned())?;
    let directory_table_end = directory_table_offset
        .checked_add(directory_bytes)
        .ok_or_else(|| "PE data-directory table offset overflow".to_owned())?;
    if directory_table_end > optional_size {
        return Err("PE data-directory table exceeds the optional header".to_owned());
    }

    let section_alignment = u64::from(read_u32(&optional, 32)?);
    let file_alignment = u64::from(read_u32(&optional, 36)?);
    if section_alignment == 0
        || file_alignment == 0
        || !section_alignment.is_power_of_two()
        || !file_alignment.is_power_of_two()
        || section_alignment < file_alignment
    {
        return Err("invalid PE section/file alignment values".to_owned());
    }
    if section_alignment < 0x1000 {
        if file_alignment != section_alignment {
            return Err(
                "low-alignment PE images must use the same file and section alignment".to_owned(),
            );
        }
    } else if !(0x200..=0x1_0000).contains(&file_alignment) {
        return Err("PE file alignment is outside the supported range".to_owned());
    }

    let entry_point = u64::from(read_u32(&optional, 16)?);
    let size_of_image = u64::from(read_u32(&optional, 56)?);
    let size_of_headers = u64::from(read_u32(&optional, 60)?);
    let subsystem = Subsystem::from_raw(read_u16(&optional, 68)?);
    if size_of_image == 0
        || size_of_headers == 0
        || size_of_image % section_alignment != 0
        || size_of_headers % file_alignment != 0
        || size_of_headers > size_of_image
        || size_of_headers > file_len
    {
        return Err("invalid PE SizeOfImage or SizeOfHeaders".to_owned());
    }

    let optional_end = range_end(optional_offset, optional_size as u64, "optional header")?;
    let section_table_size = usize::from(section_count)
        .checked_mul(40)
        .ok_or_else(|| "PE section table size overflow".to_owned())?;
    let section_table = read_file_range(reader, file_len, optional_end, section_table_size)?;
    let section_table_end = range_end(optional_end, section_table_size as u64, "section table")?;
    if section_table_end > size_of_headers {
        return Err("PE section table extends beyond SizeOfHeaders".to_owned());
    }

    let mut sections = Vec::with_capacity(usize::from(section_count));
    let mut raw_ranges: Vec<(u64, u64)> = Vec::new();
    let mut virtual_ranges: Vec<(u64, u64)> = Vec::new();

    for index in 0..usize::from(section_count) {
        let base = index * 40;
        let virtual_size = read_u32(&section_table, base + 8)?;
        let virtual_address = read_u32(&section_table, base + 12)?;
        let raw_size = read_u32(&section_table, base + 16)?;
        let raw_pointer = read_u32(&section_table, base + 20)?;
        let section_characteristics = read_u32(&section_table, base + 36)?;

        let va = u64::from(virtual_address);
        let raw_len = u64::from(raw_size);
        let raw_start = u64::from(raw_pointer);
        let virtual_len = u64::from(virtual_size.max(raw_size));

        if va % section_alignment != 0 {
            return Err(format!("section {index} has an unaligned virtual address"));
        }
        if virtual_len > 0 {
            let mapped_len = align_up(virtual_len, section_alignment)?;
            let virtual_end = range_end(va, mapped_len, "section virtual")?;
            if va < size_of_headers || virtual_end > size_of_image {
                return Err(format!(
                    "section {index} exceeds the image or overlaps headers"
                ));
            }
            if virtual_ranges
                .iter()
                .any(|(start, end)| va < *end && *start < virtual_end)
            {
                return Err(format!("section {index} overlaps another virtual section"));
            }
            virtual_ranges.push((va, virtual_end));
        }

        if raw_len > 0 {
            let raw_end = range_end(raw_start, raw_len, "section raw-data")?;
            if raw_start % file_alignment != 0
                || raw_len % file_alignment != 0
                || raw_start < size_of_headers
                || raw_end > file_len
            {
                return Err(format!("section {index} has an invalid raw-data range"));
            }
            if raw_ranges
                .iter()
                .any(|(start, end)| raw_start < *end && *start < raw_end)
            {
                return Err(format!("section {index} overlaps another raw-data range"));
            }
            raw_ranges.push((raw_start, raw_end));
        }

        sections.push(PeSection {
            virtual_size,
            virtual_address,
            raw_size,
            raw_pointer,
            characteristics: section_characteristics,
        });
    }

    if entry_point != 0
        && (entry_point >= size_of_image
            || !sections.iter().any(|section| {
                let start = u64::from(section.virtual_address);
                let raw_size = u64::from(section.raw_size);
                let file_backed_virtual_size = raw_size.min(pe_section_mapped_size(section));
                let end = start + file_backed_virtual_size;
                entry_point >= start
                    && entry_point < end
                    && section.characteristics & 0x2000_0000 != 0
            }))
    {
        return Err("PE entry point is not inside an executable section".to_owned());
    }

    let mut directories = Vec::with_capacity(number_of_directories);
    for index in 0..number_of_directories {
        let base = directory_table_offset + index * 8;
        directories.push(PeDirectory {
            address: read_u32(&optional, base)?,
            size: read_u32(&optional, base + 4)?,
        });
    }
    for (index, directory) in directories.iter().copied().enumerate() {
        validate_directory(index, directory, file_len, size_of_headers, &sections)?;
    }

    let imports = parse_imports(
        reader,
        directories.get(1).copied(),
        format,
        file_len,
        size_of_headers,
        &sections,
    )?;
    let delay_imports = parse_delay_imports(
        reader,
        directories.get(13).copied(),
        format,
        image_base,
        file_len,
        size_of_headers,
        &sections,
    )?;
    let base_relocations = parse_base_relocations(
        reader,
        directories.get(5).copied(),
        (machine, format),
        size_of_image,
        size_of_headers,
        file_len,
        &sections,
    )?;
    let image_layout = build_image_layout(
        image_base,
        entry_point,
        size_of_image,
        size_of_headers,
        section_alignment,
        file_alignment,
        &sections,
    )?;
    let exports = parse_exports(
        reader,
        directories.first().copied(),
        file_len,
        size_of_headers,
        size_of_image,
        &sections,
    )?;

    Ok(PeInfo {
        machine,
        format,
        subsystem,
        sections: section_count,
        is_dll: characteristics & 0x2000 != 0,
        imports,
        delay_imports,
        base_relocations,
        image_layout,
        exports,
    })
}

#[cfg(test)]
fn parse_pe(bytes: &[u8]) -> Result<PeInfo, String> {
    let mut cursor = Cursor::new(bytes);
    let file_len = u64::try_from(bytes.len()).map_err(|_| "PE fixture is too large".to_owned())?;
    parse_pe_reader(&mut cursor, file_len)
}

fn copy_file_range_into<R: Read + Seek>(
    reader: &mut R,
    file_len: u64,
    offset: u64,
    destination: &mut [u8],
    label: &str,
) -> Result<(), String> {
    let length =
        u64::try_from(destination.len()).map_err(|_| format!("{label} length is out of range"))?;
    let end = range_end(offset, length, label)?;
    if end > file_len {
        return Err(format!("{label} extends beyond the end of the PE file"));
    }

    reader
        .seek(SeekFrom::Start(offset))
        .map_err(|error| format!("cannot seek to {label} at 0x{offset:x}: {error}"))?;
    reader
        .read_exact(destination)
        .map_err(|error| format!("cannot read {label} at 0x{offset:x}: {error}"))?;
    Ok(())
}

fn populate_pe_image<R: Read + Seek>(
    reader: &mut R,
    file_len: u64,
    layout: &PeImageLayout,
    bytes: &mut [u8],
) -> Result<(), String> {
    let image_size = usize::try_from(layout.image_size)
        .map_err(|_| "PE image size is not addressable on this host".to_owned())?;
    if image_size == 0 {
        return Err("PE image buffer cannot have zero size".to_owned());
    }
    if image_size > MAX_PE_IMAGE_BUFFER_SIZE {
        return Err(format!(
            "PE image buffer size {image_size} exceeds the {} MiB safety limit",
            MAX_PE_IMAGE_BUFFER_SIZE / (1024 * 1024)
        ));
    }
    if bytes.len() != image_size {
        return Err("PE image destination length does not match SizeOfImage".to_owned());
    }

    let headers_size = usize::try_from(layout.headers_size)
        .map_err(|_| "PE headers size is not addressable on this host".to_owned())?;
    if headers_size == 0 || headers_size > image_size {
        return Err("PE headers do not fit inside SizeOfImage".to_owned());
    }

    bytes.fill(0);
    copy_file_range_into(
        reader,
        file_len,
        0,
        &mut bytes[..headers_size],
        "PE headers",
    )?;

    for section in &layout.sections {
        let copy_size = usize::try_from(section.copy_size)
            .map_err(|_| format!("section {} copy size is not addressable", section.index))?;
        let mapped_size = usize::try_from(section.mapped_size)
            .map_err(|_| format!("section {} mapped size is not addressable", section.index))?;
        let aligned_size = usize::try_from(section.aligned_size)
            .map_err(|_| format!("section {} aligned size is not addressable", section.index))?;
        let zero_fill_size = usize::try_from(section.zero_fill_size).map_err(|_| {
            format!(
                "section {} zero-fill size is not addressable",
                section.index
            )
        })?;
        let alignment_padding_size =
            usize::try_from(section.alignment_padding_size).map_err(|_| {
                format!(
                    "section {} alignment padding is not addressable",
                    section.index
                )
            })?;

        if copy_size > mapped_size
            || mapped_size > aligned_size
            || zero_fill_size != mapped_size - copy_size
            || alignment_padding_size != aligned_size - mapped_size
        {
            return Err(format!(
                "section {} has an inconsistent image layout plan",
                section.index
            ));
        }

        let destination_start = usize::try_from(section.virtual_address)
            .map_err(|_| format!("section {} RVA is not addressable", section.index))?;
        let destination_end = destination_start
            .checked_add(copy_size)
            .ok_or_else(|| format!("section {} destination range overflow", section.index))?;
        let mapped_end = destination_start
            .checked_add(mapped_size)
            .ok_or_else(|| format!("section {} mapped range overflow", section.index))?;
        let aligned_end = destination_start
            .checked_add(aligned_size)
            .ok_or_else(|| format!("section {} aligned range overflow", section.index))?;

        if (aligned_size > 0 && destination_start < headers_size)
            || destination_end > image_size
            || mapped_end > image_size
            || aligned_end > image_size
        {
            return Err(format!(
                "section {} destination range is outside the image or overlaps headers",
                section.index
            ));
        }

        match (copy_size, section.raw_file_offset) {
            (0, None) => {}
            (0, Some(_)) => {
                return Err(format!(
                    "section {} has a raw offset but no bytes to copy",
                    section.index
                ));
            }
            (_, None) => {
                return Err(format!(
                    "section {} is missing its raw file offset",
                    section.index
                ));
            }
            (_, Some(raw_offset)) => {
                if u64::from(section.copy_size) > u64::from(section.raw_size) {
                    return Err(format!(
                        "section {} copy size exceeds its raw file size",
                        section.index
                    ));
                }
                copy_file_range_into(
                    reader,
                    file_len,
                    u64::from(raw_offset),
                    &mut bytes[destination_start..destination_end],
                    &format!("section {} raw data", section.index),
                )?;
            }
        }
    }

    Ok(())
}

fn apply_pe32_plus_relocations(
    image: &mut [u8],
    relocations: &[PeBaseRelocation],
    actual_base: u64,
    preferred_base: u64,
) -> Result<usize, String> {
    let add_delta = actual_base >= preferred_base;
    let delta = actual_base.abs_diff(preferred_base);
    let mut patches = Vec::<(usize, u64)>::new();
    patches
        .try_reserve_exact(relocations.len())
        .map_err(|error| format!("cannot reserve PE relocation patch list: {error}"))?;

    for relocation in relocations {
        match relocation.kind {
            PeRelocationKind::Absolute => {
                if relocation.target_rva.is_some() {
                    return Err("ABSOLUTE relocation unexpectedly has a target RVA".to_owned());
                }
                continue;
            }
            PeRelocationKind::HighLow => {
                return Err(
                    "HIGHLOW relocation is not supported by the PE32+ x86-64 mapper".to_owned(),
                );
            }
            PeRelocationKind::Dir64 => {}
        }

        let target_rva = relocation
            .target_rva
            .ok_or_else(|| "DIR64 relocation is missing its target RVA".to_owned())?;
        let expected_target = u64::from(relocation.page_rva)
            .checked_add(u64::from(relocation.offset))
            .ok_or_else(|| "DIR64 relocation target calculation overflow".to_owned())?;
        if u64::from(target_rva) != expected_target {
            return Err(format!(
                "DIR64 relocation target RVA 0x{target_rva:x} does not match its page/offset"
            ));
        }

        let start = usize::try_from(target_rva)
            .map_err(|_| "DIR64 relocation target is not addressable on this host".to_owned())?;
        let end = start
            .checked_add(8)
            .ok_or_else(|| "DIR64 relocation target range overflow".to_owned())?;
        let slot = image.get(start..end).ok_or_else(|| {
            format!("DIR64 relocation target at RVA 0x{target_rva:x} exceeds the mapped image")
        })?;
        let original = u64::from_le_bytes(
            slot.try_into()
                .map_err(|_| "DIR64 relocation slot has an invalid size".to_owned())?,
        );
        let relocated = if add_delta {
            original.checked_add(delta)
        } else {
            original.checked_sub(delta)
        }
        .ok_or_else(|| {
            format!("DIR64 relocation value at RVA 0x{target_rva:x} overflows the address space")
        })?;

        patches.push((start, relocated));
    }

    if delta != 0 && patches.is_empty() {
        return Err(
            "image is mapped away from its preferred base but has no usable base relocations"
                .to_owned(),
        );
    }

    patches.sort_unstable_by_key(|(offset, _)| *offset);
    let mut previous_end = 0_usize;
    for (index, (offset, _)) in patches.iter().enumerate() {
        let end = offset
            .checked_add(8)
            .ok_or_else(|| "DIR64 relocation patch range overflow".to_owned())?;
        if index > 0 && *offset < previous_end {
            return Err(format!(
                "DIR64 relocation targets overlap at image offset 0x{offset:x}"
            ));
        }
        previous_end = end;
    }

    // Commit writes only after every target and adjusted value has passed validation.
    for (offset, value) in &patches {
        image[*offset..*offset + 8].copy_from_slice(&value.to_le_bytes());
    }

    Ok(patches.len())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct PePageProtection {
    mapped: bool,
    readable: bool,
    writable: bool,
    executable: bool,
}

fn build_page_protection_plan(
    layout: &PeImageLayout,
    page_size: usize,
) -> Result<Vec<PePageProtection>, String> {
    if page_size == 0 || !page_size.is_power_of_two() {
        return Err("host page size must be a non-zero power of two".to_owned());
    }

    let image_size = usize::try_from(layout.image_size)
        .map_err(|_| "PE image size is not addressable on this host".to_owned())?;
    let headers_size = usize::try_from(layout.headers_size)
        .map_err(|_| "PE header size is not addressable on this host".to_owned())?;
    if image_size == 0 || headers_size == 0 || headers_size > image_size {
        return Err("PE image has invalid bounds for page protection planning".to_owned());
    }

    let rounded_image_size = image_size
        .checked_add(page_size - 1)
        .ok_or_else(|| "PE page count calculation overflow".to_owned())?;
    let page_count = rounded_image_size / page_size;
    let mut pages = Vec::new();
    pages
        .try_reserve_exact(page_count)
        .map_err(|error| format!("cannot reserve PE page-protection plan: {error}"))?;
    pages.resize(page_count, PePageProtection::default());

    let header_page_end = headers_size
        .checked_add(page_size - 1)
        .ok_or_else(|| "PE header page range overflow".to_owned())?
        / page_size;
    for page in pages.iter_mut().take(header_page_end) {
        page.mapped = true;
        page.readable = true;
    }

    for section in &layout.sections {
        let start = usize::try_from(section.virtual_address)
            .map_err(|_| format!("section {} RVA is not addressable", section.index))?;
        let length = usize::try_from(section.aligned_size)
            .map_err(|_| format!("section {} aligned size is not addressable", section.index))?;
        if length == 0 {
            continue;
        }
        let end = start
            .checked_add(length)
            .ok_or_else(|| format!("section {} page range overflow", section.index))?;
        if start < headers_size || end > image_size {
            return Err(format!(
                "section {} page range is outside the image or overlaps headers",
                section.index
            ));
        }

        let first_page = start / page_size;
        let rounded_end = end
            .checked_add(page_size - 1)
            .ok_or_else(|| format!("section {} page alignment overflow", section.index))?;
        let last_page = rounded_end / page_size;
        if last_page > pages.len() {
            return Err(format!(
                "section {} page range exceeds the image protection plan",
                section.index
            ));
        }

        for page in &mut pages[first_page..last_page] {
            page.mapped = true;
            page.readable |= section.readable;
            page.writable |= section.writable;
            page.executable |= section.executable;
        }
    }

    for (index, page) in pages.iter().enumerate() {
        if page.writable && page.executable {
            return Err(format!(
                "PE image page {index} would be writable and executable, violating W^X"
            ));
        }
    }

    Ok(pages)
}

#[cfg(target_os = "linux")]
fn system_page_size() -> Result<usize, String> {
    unsafe extern "C" {
        fn getpagesize() -> i32;
    }

    // SAFETY: getpagesize has no arguments and returns the host's page size.
    let raw_page_size = unsafe { getpagesize() };
    let page_size = usize::try_from(raw_page_size)
        .map_err(|_| "Linux returned an invalid memory page size".to_owned())?;
    if page_size == 0 || !page_size.is_power_of_two() {
        return Err("Linux returned a non-power-of-two memory page size".to_owned());
    }
    Ok(page_size)
}

fn materialize_pe_image<R: Read + Seek>(
    reader: &mut R,
    file_len: u64,
    layout: &PeImageLayout,
) -> Result<PeImageBuffer, String> {
    let image_size = usize::try_from(layout.image_size)
        .map_err(|_| "PE image size is not addressable on this host".to_owned())?;
    if image_size > MAX_PE_IMAGE_BUFFER_SIZE {
        return Err(format!(
            "PE image buffer size {image_size} exceeds the {} MiB safety limit",
            MAX_PE_IMAGE_BUFFER_SIZE / (1024 * 1024)
        ));
    }

    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(image_size)
        .map_err(|error| format!("cannot reserve PE image buffer: {error}"))?;
    bytes.resize(image_size, 0);
    populate_pe_image(reader, file_len, layout, &mut bytes)?;
    Ok(PeImageBuffer { bytes })
}

#[cfg(target_os = "linux")]
#[derive(Debug)]
struct MappedPeImage {
    address: NonNull<u8>,
    length: usize,
}

#[cfg(target_os = "linux")]
impl MappedPeImage {
    fn new(length: usize) -> Result<Self, String> {
        if length == 0 {
            return Err("cannot map an empty PE image".to_owned());
        }
        if length > MAX_PE_IMAGE_BUFFER_SIZE {
            return Err(format!(
                "PE image mapping size {length} exceeds the {} MiB safety limit",
                MAX_PE_IMAGE_BUFFER_SIZE / (1024 * 1024)
            ));
        }

        const PROT_READ: i32 = 0x1;
        const PROT_WRITE: i32 = 0x2;
        const MAP_PRIVATE: i32 = 0x02;
        const MAP_ANONYMOUS: i32 = 0x20;

        unsafe extern "C" {
            fn mmap(
                address: *mut c_void,
                length: usize,
                protection: i32,
                flags: i32,
                file_descriptor: i32,
                offset: i64,
            ) -> *mut c_void;
            fn munmap(address: *mut c_void, length: usize) -> i32;
        }

        // SAFETY: null requests an OS-selected address; this bounded anonymous
        // private mapping deliberately does not request PROT_EXEC.
        let raw_address = unsafe {
            mmap(
                std::ptr::null_mut(),
                length,
                PROT_READ | PROT_WRITE,
                MAP_PRIVATE | MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        if raw_address as isize == -1 {
            return Err(format!(
                "cannot reserve non-executable PE memory: {}",
                std::io::Error::last_os_error()
            ));
        }
        let Some(address) = NonNull::new(raw_address.cast::<u8>()) else {
            // SAFETY: a successful null-address mapping must still be released.
            let _ = unsafe { munmap(raw_address, length) };
            return Err("operating system returned a null PE mapping".to_owned());
        };

        Ok(Self { address, length })
    }

    fn as_mut_slice(&mut self) -> &mut [u8] {
        // SAFETY: this object uniquely owns a writable mapping of the requested length.
        unsafe { slice::from_raw_parts_mut(self.address.as_ptr(), self.length) }
    }

    fn as_slice(&self) -> &[u8] {
        // SAFETY: this object owns a readable mapping of the requested length.
        unsafe { slice::from_raw_parts(self.address.as_ptr(), self.length) }
    }

    fn len(&self) -> usize {
        self.length
    }

    fn apply_page_protections(
        &mut self,
        pages: &[PePageProtection],
        page_size: usize,
    ) -> Result<(), String> {
        if page_size == 0 || !page_size.is_power_of_two() {
            return Err("host page size must be a non-zero power of two".to_owned());
        }
        let expected_pages = self
            .length
            .checked_add(page_size - 1)
            .ok_or_else(|| "mapped PE page count overflow".to_owned())?
            / page_size;
        if pages.len() != expected_pages {
            return Err("PE page-protection plan does not match the mapped image".to_owned());
        }

        const PROT_NONE: i32 = 0;
        const PROT_READ: i32 = 0x1;
        const PROT_WRITE: i32 = 0x2;
        const PROT_EXEC: i32 = 0x4;

        unsafe extern "C" {
            fn mprotect(address: *mut c_void, length: usize, protection: i32) -> i32;
        }

        let page_flags = |page: PePageProtection| {
            if !page.mapped {
                return PROT_NONE;
            }
            (if page.readable { PROT_READ } else { 0 })
                | (if page.writable { PROT_WRITE } else { 0 })
                | (if page.executable { PROT_EXEC } else { 0 })
        };

        let mut first_page = 0_usize;
        while first_page < pages.len() {
            let protection = page_flags(pages[first_page]);
            let mut end_page = first_page + 1;
            while end_page < pages.len() && page_flags(pages[end_page]) == protection {
                end_page += 1;
            }

            let offset = first_page
                .checked_mul(page_size)
                .ok_or_else(|| "PE page-protection offset overflow".to_owned())?;
            let length = (end_page - first_page)
                .checked_mul(page_size)
                .ok_or_else(|| "PE page-protection length overflow".to_owned())?;
            if offset >= self.length {
                return Err("PE page-protection range starts outside the mapping".to_owned());
            }

            // SAFETY: mmap returns a page-aligned region; the checked page span
            // stays within its kernel-rounded allocation.
            let address = unsafe { self.address.as_ptr().add(offset).cast::<c_void>() };
            // SAFETY: address and length describe a valid page-aligned subrange
            // of this exclusively owned mapping.
            let result = unsafe { mprotect(address, length, protection) };
            if result != 0 {
                return Err(format!(
                    "cannot protect PE image pages {first_page}..{end_page}: {}",
                    std::io::Error::last_os_error()
                ));
            }
            first_page = end_page;
        }

        Ok(())
    }
}

#[cfg(target_os = "linux")]
impl Drop for MappedPeImage {
    fn drop(&mut self) {
        unsafe extern "C" {
            fn munmap(address: *mut c_void, length: usize) -> i32;
        }

        // SAFETY: address and length are the exact region returned by mmap.
        let result = unsafe { munmap(self.address.as_ptr().cast::<c_void>(), self.length) };
        if result != 0 {
            eprintln!(
                "aceris-exe: warning: cannot release PE mapping: {}",
                std::io::Error::last_os_error()
            );
        }
    }
}

#[cfg(target_os = "linux")]
fn map_pe_image<R: Read + Seek>(
    reader: &mut R,
    file_len: u64,
    layout: &PeImageLayout,
) -> Result<MappedPeImage, String> {
    let image_size = usize::try_from(layout.image_size)
        .map_err(|_| "PE image size is not addressable on this host".to_owned())?;
    let mut mapping = MappedPeImage::new(image_size)?;
    populate_pe_image(reader, file_len, layout, mapping.as_mut_slice())?;
    Ok(mapping)
}

#[cfg(target_os = "linux")]
fn map_path(path: &Path) -> Result<(), String> {
    let mut file =
        File::open(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let file_len = file
        .metadata()
        .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?
        .len();
    let info = parse_pe_reader(&mut file, file_len)?;
    if info.machine != Machine::X86_64 || info.format != PeFormat::Pe32Plus {
        return Err(
            "relocation application currently supports only PE32+ x86-64 images".to_owned(),
        );
    }
    let mut mapping = map_pe_image(&mut file, file_len, &info.image_layout)?;
    let actual_base = u64::try_from(mapping.address.as_ptr() as usize)
        .map_err(|_| "mapped PE base address is out of range".to_owned())?;
    let relocations_applied = apply_pe32_plus_relocations(
        mapping.as_mut_slice(),
        &info.base_relocations,
        actual_base,
        info.image_layout.preferred_image_base,
    )?;
    let page_size = system_page_size()?;
    let page_protections = build_page_protection_plan(&info.image_layout, page_size)?;
    mapping.apply_page_protections(&page_protections, page_size)?;
    let mapped_pages = page_protections.iter().filter(|page| page.mapped).count();
    let executable_pages = page_protections
        .iter()
        .filter(|page| page.executable)
        .count();
    let writable_pages = page_protections.iter().filter(|page| page.writable).count();

    println!("Aceris PE Runtime — virtual image mapping validation");
    println!("File:               {}", path.display());
    println!("Architecture:       {}", info.machine.label());
    println!("Mapped image:       {} bytes", mapping.len());
    println!("Base address:       {:p}", mapping.address.as_ptr());
    println!("Relocations applied: {relocations_applied}");
    println!(
        "Page protections:   {mapped_pages} mapped, {} inaccessible",
        page_protections.len() - mapped_pages
    );
    println!("Executable pages:   {executable_pages}");
    println!("Writable pages:     {writable_pages}");
    println!("Protection policy:  per-page permissions, W^X enforced");
    println!("Header signature:   {:?}", &mapping.as_slice()[..2]);
    println!(
        "Entry point RVA:    {:?}",
        info.image_layout.entry_point_rva
    );
    println!("Result:             image mapped into this process; mapping released on exit");
    println!("Note: imports, page protections and execution are not performed.");
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn map_path(_path: &Path) -> Result<(), String> {
    Err("real PE image mapping is currently implemented only for Linux hosts".to_owned())
}

fn read_file_range<R: Read + Seek>(
    reader: &mut R,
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

    reader
        .seek(SeekFrom::Start(offset))
        .map_err(|error| format!("cannot seek to PE header at 0x{offset:x}: {error}"))?;

    let mut bytes = vec![0_u8; length];
    reader
        .read_exact(&mut bytes)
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
    parse_pe_reader(&mut file, file_len)
}

fn materialize_path(path: &Path) -> Result<(PeInfo, PeImageBuffer), String> {
    let mut file =
        File::open(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let file_len = file
        .metadata()
        .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?
        .len();
    let info = parse_pe_reader(&mut file, file_len)?;
    let image = materialize_pe_image(&mut file, file_len, &info.image_layout)?;
    Ok((info, image))
}

fn print_materialized_summary(path: &Path, info: &PeInfo, image: &PeImageBuffer) {
    let copied_section_bytes: u64 = info
        .image_layout
        .sections
        .iter()
        .map(|section| u64::from(section.copy_size))
        .sum();
    let zero_fill_bytes: u64 = info
        .image_layout
        .sections
        .iter()
        .map(|section| u64::from(section.zero_fill_size))
        .sum();
    let alignment_padding_bytes: u64 = info
        .image_layout
        .sections
        .iter()
        .map(|section| u64::from(section.alignment_padding_size))
        .sum();

    println!("Aceris PE Runtime — image buffer validation");
    println!("File:               {}", path.display());
    println!("Architecture:       {}", info.machine.label());
    println!("Image buffer:       {} bytes", image.bytes.len());
    println!(
        "Headers copied:     {} bytes",
        info.image_layout.headers_size
    );
    println!("Section data copied: {copied_section_bytes} bytes");
    println!("Virtual zero-fill:  {zero_fill_bytes} bytes");
    println!("Alignment padding:  {alignment_padding_bytes} bytes");
    println!(
        "Entry point:        {:?}",
        info.image_layout.entry_point_rva
    );
    println!("Result:             image materialized in a non-executable byte buffer");
    println!(
        "Note: relocations, OS page protections, import resolution and execution are not performed."
    );
}

fn print_info(path: &Path, info: &PeInfo) {
    println!("Aceris PE Runtime — executable inspection");
    println!("File:       {}", path.display());
    println!("Format:     {}", info.format.label());
    println!("Machine:    {}", info.machine.label());
    println!("Subsystem:  {}", info.subsystem.label());
    println!("Sections:   {}", info.sections);
    println!("Image type: {}", if info.is_dll { "DLL" } else { "EXE" });
    println!("Imports:    {} DLL(s)", info.imports.len());
    for import in &info.imports {
        println!("  {} ({} symbol(s))", import.library, import.symbols.len());
        for symbol in import.symbols.iter().take(8) {
            match symbol {
                PeImportSymbol::Name { hint, name } => {
                    println!("    {name} (hint {hint})");
                }
                PeImportSymbol::Ordinal(ordinal) => {
                    println!("    ordinal #{ordinal}");
                }
            }
        }
        if import.symbols.len() > 8 {
            println!("    ... {} more", import.symbols.len() - 8);
        }
    }
    println!("Delay imports: {} DLL(s)", info.delay_imports.len());
    for import in &info.delay_imports {
        println!("  {} ({} symbol(s))", import.library, import.symbols.len());
        for symbol in import.symbols.iter().take(8) {
            match symbol {
                PeImportSymbol::Name { hint, name } => {
                    println!("    {name} (hint {hint})");
                }
                PeImportSymbol::Ordinal(ordinal) => {
                    println!("    ordinal #{ordinal}");
                }
            }
        }
        if import.symbols.len() > 8 {
            println!("    ... {} more", import.symbols.len() - 8);
        }
        println!(
            "    IAT RVA 0x{:x}; module handle {}; bound IAT {}; unload IAT {}; timestamp 0x{:08x}",
            import.iat_rva,
            import
                .module_handle_rva
                .map_or_else(|| "none".to_owned(), |rva| format!("0x{rva:x}")),
            import
                .bound_iat_rva
                .map_or_else(|| "none".to_owned(), |rva| format!("0x{rva:x}")),
            import
                .unload_iat_rva
                .map_or_else(|| "none".to_owned(), |rva| format!("0x{rva:x}")),
            import.timestamp
        );
    }
    println!(
        "Image mapping plan: {} bytes; preferred base 0x{:x}",
        info.image_layout.image_size, info.image_layout.preferred_image_base
    );
    println!(
        "  headers: file offset 0x0 -> RVA 0x0 ({} bytes)",
        info.image_layout.headers_size
    );
    if let Some(entry_point) = info.image_layout.entry_point_rva {
        println!("  entry point RVA: 0x{entry_point:x}");
    }
    for section in &info.image_layout.sections {
        let protection = format!(
            "{}{}{}",
            if section.readable { "R" } else { "-" },
            if section.writable { "W" } else { "-" },
            if section.executable { "X" } else { "-" }
        );
        println!(
            "  section {}: RVA 0x{:x}, raw {:?} ({} bytes on disk, {} copied), mapped {} bytes, zero-fill {} bytes, padding {} bytes, align {}, protection {}",
            section.index,
            section.virtual_address,
            section
                .raw_file_offset
                .map(|offset| format!("0x{offset:x}")),
            section.raw_size,
            section.copy_size,
            section.mapped_size,
            section.zero_fill_size,
            section.alignment_padding_size,
            section.aligned_size,
            protection
        );
    }
    println!(
        "Base relocations: {} entr(y/ies)",
        info.base_relocations.len()
    );
    for relocation in info.base_relocations.iter().take(16) {
        match relocation.kind {
            PeRelocationKind::Absolute => {
                println!("  page RVA 0x{:x}: ABSOLUTE padding", relocation.page_rva);
            }
            PeRelocationKind::HighLow => {
                println!(
                    "  page RVA 0x{:x} + 0x{:03x}: HIGHLOW -> RVA 0x{:x}",
                    relocation.page_rva,
                    relocation.offset,
                    relocation.target_rva.unwrap_or_default()
                );
            }
            PeRelocationKind::Dir64 => {
                println!(
                    "  page RVA 0x{:x} + 0x{:03x}: DIR64 -> RVA 0x{:x}",
                    relocation.page_rva,
                    relocation.offset,
                    relocation.target_rva.unwrap_or_default()
                );
            }
        }
    }
    if info.base_relocations.len() > 16 {
        println!(
            "  ... {} more relocation entr(y/ies)",
            info.base_relocations.len() - 16
        );
    }
    println!("Exports:    {} symbol(s)", info.exports.len());
    for export in info.exports.iter().take(16) {
        let names = if export.names.is_empty() {
            "<ordinal only>".to_owned()
        } else {
            export.names.join(", ")
        };
        match &export.target {
            PeExportTarget::Address(rva) => {
                println!("  ordinal {}: {} -> RVA 0x{rva:x}", export.ordinal, names);
            }
            PeExportTarget::Forwarder(target) => {
                println!(
                    "  ordinal {}: {} -> {target} (forwarder)",
                    export.ordinal, names
                );
            }
        }
    }
    if info.exports.len() > 16 {
        println!("  ... {} more export(s)", info.exports.len() - 16);
    }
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
    eprintln!("  aceris-exe materialize <file.exe>");
    eprintln!("  aceris-exe map <file.exe>");
    eprintln!("  aceris-exe run <file.exe> [arguments...]");
    eprintln!();
    eprintln!("inspect reads PE metadata without executing the file.");
    eprintln!("materialize builds a bounded, non-executable image byte buffer for validation.");
    eprintln!("map reserves a bounded read/write, non-executable virtual mapping in this process.");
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
        "materialize" => {
            let Some(file) = args.next() else {
                print_usage();
                return ExitCode::from(2);
            };
            if args.next().is_some() {
                eprintln!("materialize accepts exactly one file path");
                return ExitCode::from(2);
            }

            let path = PathBuf::from(file);
            match materialize_path(&path) {
                Ok((info, image)) => {
                    print_materialized_summary(&path, &info, &image);
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("aceris-exe: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        "map" => {
            let Some(file) = args.next() else {
                print_usage();
                return ExitCode::from(2);
            };
            if args.next().is_some() {
                eprintln!("map accepts exactly one file path");
                return ExitCode::from(2);
            }

            let path = PathBuf::from(file);
            match map_path(&path) {
                Ok(()) => ExitCode::SUCCESS,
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

    #[test]
    fn classifies_supported_win32_import_libraries_case_insensitively() {
        for (input, expected) in [
            ("KERNEL32.dll", Win32ImportLibrary::Kernel32),
            ("kernelbase.DLL", Win32ImportLibrary::KernelBase),
            ("NTDLL.DLL", Win32ImportLibrary::Ntdll),
            ("User32.dll", Win32ImportLibrary::User32),
            ("GDI32.DLL", Win32ImportLibrary::Gdi32),
            ("Advapi32.dll", Win32ImportLibrary::Advapi32),
            ("Ws2_32.DLL", Win32ImportLibrary::Ws2_32),
        ] {
            let actual = Win32ImportLibrary::from_import_name(input).unwrap();
            assert_eq!(actual, expected);
            assert_eq!(actual.canonical_name(), input.to_ascii_lowercase());
        }
    }

    #[test]
    fn rejects_unlisted_or_path_like_import_library_names() {
        for input in [
            "unknown.dll",
            "../kernel32.dll",
            "C:\\Windows\\kernel32.dll",
            " kernel32.dll",
            "kernel32.dll ",
            "kernel32.dll:evil",
            "",
        ] {
            assert!(
                Win32ImportLibrary::from_import_name(input).is_err(),
                "unexpectedly accepted {input:?}"
            );
        }
    }

    fn make_pe(machine: u16, format: u16, subsystem: u16, characteristics: u16) -> Vec<u8> {
        let optional_size: usize = match format {
            0x010b => 0x00e0,
            _ => 0x00f0,
        };
        let mut data = vec![0_u8; 0x400];
        data[0..2].copy_from_slice(b"MZ");
        data[0x3c..0x40].copy_from_slice(&0x80_u32.to_le_bytes());

        let pe = 0x80;
        data[pe..pe + 4].copy_from_slice(b"PE\0\0");

        let coff = pe + 4;
        data[coff..coff + 2].copy_from_slice(&machine.to_le_bytes());
        data[coff + 2..coff + 4].copy_from_slice(&1_u16.to_le_bytes());
        data[coff + 16..coff + 18].copy_from_slice(&(optional_size as u16).to_le_bytes());
        data[coff + 18..coff + 20].copy_from_slice(&characteristics.to_le_bytes());

        let optional = coff + 20;
        data[optional..optional + 2].copy_from_slice(&format.to_le_bytes());
        data[optional + 16..optional + 20].copy_from_slice(&0x1000_u32.to_le_bytes());
        data[optional + 32..optional + 36].copy_from_slice(&0x1000_u32.to_le_bytes());
        data[optional + 36..optional + 40].copy_from_slice(&0x0200_u32.to_le_bytes());
        data[optional + 56..optional + 60].copy_from_slice(&0x2000_u32.to_le_bytes());
        data[optional + 60..optional + 64].copy_from_slice(&0x0200_u32.to_le_bytes());
        data[optional + 68..optional + 70].copy_from_slice(&subsystem.to_le_bytes());

        let directory_count_offset = if format == 0x010b { 92 } else { 108 };
        data[optional + directory_count_offset..optional + directory_count_offset + 4]
            .copy_from_slice(&16_u32.to_le_bytes());

        let section = optional + optional_size;
        data[section..section + 5].copy_from_slice(b".text");
        data[section + 8..section + 12].copy_from_slice(&0x0100_u32.to_le_bytes());
        data[section + 12..section + 16].copy_from_slice(&0x1000_u32.to_le_bytes());
        data[section + 16..section + 20].copy_from_slice(&0x0200_u32.to_le_bytes());
        data[section + 20..section + 24].copy_from_slice(&0x0200_u32.to_le_bytes());
        data[section + 36..section + 40].copy_from_slice(&0x6000_0020_u32.to_le_bytes());

        data
    }

    fn make_pe_with_imports() -> Vec<u8> {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let optional = 0x80 + 4 + 20;
        let import_directory = optional + 112 + 8;
        data[import_directory..import_directory + 4].copy_from_slice(&0x1040_u32.to_le_bytes());
        data[import_directory + 4..import_directory + 8].copy_from_slice(&40_u32.to_le_bytes());

        let descriptor = 0x240;
        data[descriptor..descriptor + 4].copy_from_slice(&0x1080_u32.to_le_bytes());
        data[descriptor + 12..descriptor + 16].copy_from_slice(&0x10a0_u32.to_le_bytes());
        data[descriptor + 16..descriptor + 20].copy_from_slice(&0x10b0_u32.to_le_bytes());

        data[0x280..0x288].copy_from_slice(&0x10d0_u64.to_le_bytes());
        data[0x288..0x290].copy_from_slice(&(0x8000_0000_0000_0000_u64 | 7).to_le_bytes());
        data[0x2a0..0x2ad].copy_from_slice(b"KERNEL32.dll\0");
        data[0x2d0..0x2d2].copy_from_slice(&3_u16.to_le_bytes());
        data[0x2d2..0x2de].copy_from_slice(b"CreateFileW\0");
        data
    }

    fn make_pe_with_delay_imports() -> Vec<u8> {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let optional = 0x80 + 4 + 20;
        let delay_directory = optional + 112 + 13 * 8;
        data[delay_directory..delay_directory + 4].copy_from_slice(&0x1040_u32.to_le_bytes());
        data[delay_directory + 4..delay_directory + 8].copy_from_slice(&64_u32.to_le_bytes());

        let descriptor = 0x240;
        for (offset, value) in [
            (0, 1_u32),
            (4, 0x10a0),
            (8, 0x10b8),
            (12, 0x10c0),
            (16, 0x1080),
            (20, 0x10d0),
            (24, 0x10d8),
            (28, 0x1234),
        ] {
            data[descriptor + offset..descriptor + offset + 4]
                .copy_from_slice(&value.to_le_bytes());
        }

        data[0x280..0x288].copy_from_slice(&0x10e0_u64.to_le_bytes());
        data[0x288..0x290].copy_from_slice(&(0x8000_0000_0000_0000_u64 | 17).to_le_bytes());
        data[0x2a0..0x2ab].copy_from_slice(b"USER32.dll\0");
        data[0x2e0..0x2e2].copy_from_slice(&5_u16.to_le_bytes());
        data[0x2e2..0x2ed].copy_from_slice(b"DelayOpenW\0");
        data
    }

    fn make_pe_with_base_relocations() -> Vec<u8> {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let optional = 0x80 + 4 + 20;
        let relocation_directory = optional + 112 + 5 * 8;
        data[relocation_directory..relocation_directory + 4]
            .copy_from_slice(&0x1040_u32.to_le_bytes());
        data[relocation_directory + 4..relocation_directory + 8]
            .copy_from_slice(&12_u32.to_le_bytes());

        let block = 0x240;
        data[block..block + 4].copy_from_slice(&0x1000_u32.to_le_bytes());
        data[block + 4..block + 8].copy_from_slice(&12_u32.to_le_bytes());
        data[block + 8..block + 10].copy_from_slice(&0xa018_u16.to_le_bytes());
        data[block + 10..block + 12].copy_from_slice(&0x0010_u16.to_le_bytes());
        data
    }

    fn make_pe_with_exports() -> Vec<u8> {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x2002);
        let optional = 0x80 + 4 + 20;
        let export_directory = optional + 112;
        let section = 0x80 + 4 + 20 + 0x00f0;
        data[section + 8..section + 12].copy_from_slice(&0x0200_u32.to_le_bytes());
        data[export_directory..export_directory + 4].copy_from_slice(&0x1040_u32.to_le_bytes());
        data[export_directory + 4..export_directory + 8].copy_from_slice(&0x0100_u32.to_le_bytes());

        let header = 0x240;
        data[header + 12..header + 16].copy_from_slice(&0x10c0_u32.to_le_bytes());
        data[header + 16..header + 20].copy_from_slice(&1_u32.to_le_bytes());
        data[header + 20..header + 24].copy_from_slice(&2_u32.to_le_bytes());
        data[header + 24..header + 28].copy_from_slice(&1_u32.to_le_bytes());
        data[header + 28..header + 32].copy_from_slice(&0x1080_u32.to_le_bytes());
        data[header + 32..header + 36].copy_from_slice(&0x1088_u32.to_le_bytes());
        data[header + 36..header + 40].copy_from_slice(&0x108c_u32.to_le_bytes());

        data[0x280..0x284].copy_from_slice(&0x1180_u32.to_le_bytes());
        data[0x284..0x288].copy_from_slice(&0x10d0_u32.to_le_bytes());
        data[0x288..0x28c].copy_from_slice(&0x10e0_u32.to_le_bytes());
        data[0x28c..0x28e].copy_from_slice(&0_u16.to_le_bytes());
        data[0x2c0..0x2cb].copy_from_slice(b"sample.dll\0");
        data[0x2d0..0x2df].copy_from_slice(b"KERNEL32.Sleep\0");
        data[0x2e0..0x2ec].copy_from_slice(b"AcerisEntry\0");
        data
    }

    #[test]
    fn parses_rva_based_delay_imports_and_optional_tables() {
        let info = parse_pe(&make_pe_with_delay_imports()).expect("valid PE with delay imports");
        assert_eq!(info.delay_imports.len(), 1);
        let import = &info.delay_imports[0];
        assert_eq!(import.library, "USER32.dll");
        assert_eq!(import.symbols.len(), 2);
        assert_eq!(
            import.symbols[0],
            PeImportSymbol::Name {
                hint: 5,
                name: "DelayOpenW".to_owned()
            }
        );
        assert_eq!(import.symbols[1], PeImportSymbol::Ordinal(17));
        assert_eq!(import.module_handle_rva, Some(0x10b8));
        assert_eq!(import.iat_rva, 0x10c0);
        assert_eq!(import.bound_iat_rva, Some(0x10d0));
        assert_eq!(import.unload_iat_rva, Some(0x10d8));
        assert_eq!(import.timestamp, 0x1234);
    }

    #[test]
    fn rejects_reserved_delay_import_attribute_bits() {
        let mut data = make_pe_with_delay_imports();
        data[0x240..0x244].copy_from_slice(&3_u32.to_le_bytes());
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("reserved attribute bits")
        );
    }

    #[test]
    fn rejects_delay_import_directory_without_terminator() {
        let mut data = make_pe_with_delay_imports();
        let delay_directory = 0x80 + 4 + 20 + 112 + 13 * 8;
        data[delay_directory + 4..delay_directory + 8].copy_from_slice(&32_u32.to_le_bytes());
        assert!(parse_pe(&data).unwrap_err().contains("no null terminator"));
    }

    #[test]
    fn parses_legacy_va_based_delay_import_descriptors() {
        let mut data = make_pe(0x014c, 0x010b, 3, 0x0002);
        let optional = 0x80 + 4 + 20;
        data[optional + 28..optional + 32].copy_from_slice(&0x0040_0000_u32.to_le_bytes());
        let delay_directory = optional + 96 + 13 * 8;
        data[delay_directory..delay_directory + 4].copy_from_slice(&0x1040_u32.to_le_bytes());
        data[delay_directory + 4..delay_directory + 8].copy_from_slice(&64_u32.to_le_bytes());

        let descriptor = 0x240;
        for (offset, value) in [
            (0, 0_u32),
            (4, 0x0040_10a0),
            (8, 0x0040_10b8),
            (12, 0x0040_10c0),
            (16, 0x0040_1080),
            (20, 0_u32),
            (24, 0_u32),
            (28, 0x4321_u32),
        ] {
            data[descriptor + offset..descriptor + offset + 4]
                .copy_from_slice(&value.to_le_bytes());
        }
        data[0x280..0x284].copy_from_slice(&0x10e0_u32.to_le_bytes());
        data[0x284..0x288].copy_from_slice(&(0x8000_0000_u32 | 17).to_le_bytes());
        data[0x2a0..0x2ab].copy_from_slice(b"USER32.dll\0");
        data[0x2e0..0x2e2].copy_from_slice(&5_u16.to_le_bytes());
        data[0x2e2..0x2ed].copy_from_slice(b"DelayOpenW\0");

        let info = parse_pe(&data).expect("valid legacy VA-based PE delay imports");
        assert_eq!(info.delay_imports.len(), 1);
        assert_eq!(info.delay_imports[0].library, "USER32.dll");
        assert_eq!(info.delay_imports[0].iat_rva, 0x10c0);
        assert_eq!(info.delay_imports[0].timestamp, 0x4321);
    }

    #[test]
    fn builds_image_mapping_plan_with_header_copy_and_zero_fill() {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let optional = 0x80 + 4 + 20;
        let section = 0x80 + 4 + 20 + 0x00f0;
        data[optional + 16..optional + 20].copy_from_slice(&0x1010_u32.to_le_bytes());
        data[optional + 24..optional + 32].copy_from_slice(&0x1_4000_0000_u64.to_le_bytes());
        data[section + 8..section + 12].copy_from_slice(&0x0300_u32.to_le_bytes());

        let info = parse_pe(&data).expect("valid image with virtual zero-fill tail");
        let layout = &info.image_layout;
        assert_eq!(layout.preferred_image_base, 0x1_4000_0000);
        assert_eq!(layout.entry_point_rva, Some(0x1010));
        assert_eq!(layout.image_size, 0x2000);
        assert_eq!(layout.headers_size, 0x0200);
        assert_eq!(layout.section_alignment, 0x1000);
        assert_eq!(layout.file_alignment, 0x0200);
        assert_eq!(layout.sections.len(), 1);
        assert_eq!(layout.sections[0].raw_file_offset, Some(0x0200));
        assert_eq!(layout.sections[0].raw_size, 0x0200);
        assert_eq!(layout.sections[0].copy_size, 0x0200);
        assert_eq!(layout.sections[0].mapped_size, 0x0300);
        assert_eq!(layout.sections[0].aligned_size, 0x1000);
        assert_eq!(layout.sections[0].zero_fill_size, 0x0100);
        assert_eq!(layout.sections[0].alignment_padding_size, 0x0d00);
        assert!(layout.sections[0].readable);
        assert!(!layout.sections[0].writable);
        assert!(layout.sections[0].executable);
    }

    #[test]
    fn materializes_headers_sections_and_zero_fills_virtual_tail() {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let optional = 0x80 + 4 + 20;
        let section = 0x80 + 4 + 20 + 0x00f0;
        data[0x100] = 0xa5;
        data[optional + 16..optional + 20].copy_from_slice(&0x1010_u32.to_le_bytes());
        data[section + 8..section + 12].copy_from_slice(&0x0300_u32.to_le_bytes());
        data[0x0200..0x0400].fill(0x5a);

        let info = parse_pe(&data).expect("valid PE image");
        let file_len = u64::try_from(data.len()).expect("fixture length");
        let mut cursor = Cursor::new(data);
        let image = materialize_pe_image(&mut cursor, file_len, &info.image_layout)
            .expect("materialize validated PE layout");

        assert_eq!(image.bytes.len(), 0x2000);
        assert_eq!(image.bytes[0x100], 0xa5);
        assert!(image.bytes[0x200..0x1000].iter().all(|byte| *byte == 0));
        assert!(image.bytes[0x1000..0x1200].iter().all(|byte| *byte == 0x5a));
        assert!(image.bytes[0x1200..0x2000].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn materialization_does_not_copy_raw_alignment_padding() {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        data[0x0200..0x0300].fill(0x11);
        data[0x0300..0x0400].fill(0xee);

        let info = parse_pe(&data).expect("valid PE with raw padding");
        let file_len = u64::try_from(data.len()).expect("fixture length");
        let mut cursor = Cursor::new(data);
        let image = materialize_pe_image(&mut cursor, file_len, &info.image_layout)
            .expect("materialize bounded section bytes");

        assert!(image.bytes[0x1000..0x1100].iter().all(|byte| *byte == 0x11));
        assert!(image.bytes[0x1100..0x2000].iter().all(|byte| *byte == 0));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn maps_materialized_image_as_read_write_and_non_executable() {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let section = 0x80 + 4 + 20 + 0x00f0;
        data[section + 8..section + 12].copy_from_slice(&0x0300_u32.to_le_bytes());
        data[0x100] = 0xa5;
        data[0x0200..0x0400].fill(0x5a);
        let info = parse_pe(&data).expect("valid PE fixture");
        let file_len = u64::try_from(data.len()).expect("fixture length");
        let mut cursor = Cursor::new(data);
        let mapping = map_pe_image(&mut cursor, file_len, &info.image_layout)
            .expect("map PE image in non-executable memory");

        assert_eq!(mapping.len(), info.image_layout.image_size as usize);
        assert_eq!(&mapping.as_slice()[0x100..0x101], &[0xa5]);
        assert!(
            mapping.as_slice()[0x1000..0x1200]
                .iter()
                .all(|byte| *byte == 0x5a)
        );
        assert!(
            mapping.as_slice()[0x1200..0x1300]
                .iter()
                .all(|byte| *byte == 0)
        );
        assert!(mapping.as_slice()[0x1300..].iter().all(|byte| *byte == 0));

        let address = mapping.address.as_ptr() as usize;
        let maps = std::fs::read_to_string("/proc/self/maps")
            .expect("Linux process memory map is available");
        let permissions = maps
            .lines()
            .find_map(|line| {
                let mut fields = line.split_whitespace();
                let range = fields.next()?;
                let permissions = fields.next()?;
                let (start, end) = range.split_once('-')?;
                let start = usize::from_str_radix(start, 16).ok()?;
                let end = usize::from_str_radix(end, 16).ok()?;
                (address >= start && address < end).then_some(permissions)
            })
            .expect("mapped address appears in /proc/self/maps");
        assert!(
            permissions.starts_with("rw-"),
            "unexpected permissions: {permissions}"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn rejects_virtual_mapping_above_the_safety_limit() {
        let error = MappedPeImage::new(MAX_PE_IMAGE_BUFFER_SIZE + 1)
            .expect_err("oversized mapping must be rejected");
        assert!(error.contains("safety limit"));
    }

    #[test]
    fn materialization_enforces_image_buffer_size_limit_before_allocation() {
        let data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let mut info = parse_pe(&data).expect("valid PE");
        info.image_layout.image_size =
            u32::try_from(MAX_PE_IMAGE_BUFFER_SIZE + 1).expect("limit fits in u32");
        let mut cursor = Cursor::new(data.clone());

        let error = materialize_pe_image(
            &mut cursor,
            u64::try_from(data.len()).expect("fixture length"),
            &info.image_layout,
        )
        .unwrap_err();
        assert!(error.contains("safety limit"));
    }

    #[test]
    fn materialization_rejects_raw_section_ranges_outside_the_file() {
        let data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let mut info = parse_pe(&data).expect("valid PE");
        info.image_layout.sections[0].raw_file_offset = Some(u32::MAX);
        let mut cursor = Cursor::new(data.clone());

        let error = materialize_pe_image(
            &mut cursor,
            u64::try_from(data.len()).expect("fixture length"),
            &info.image_layout,
        )
        .unwrap_err();
        assert!(error.contains("extends beyond the end of the PE file"));
    }

    #[test]
    fn preserves_raw_bytes_when_raw_size_exceeds_virtual_size() {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let section = 0x80 + 4 + 20 + 0x00f0;
        data[section + 8..section + 12].copy_from_slice(&0x0100_u32.to_le_bytes());

        let info = parse_pe(&data).expect("valid image with padded raw section");
        let plan = &info.image_layout.sections[0];
        assert_eq!(plan.raw_size, 0x0200);
        assert_eq!(plan.copy_size, 0x0100);
        assert_eq!(plan.mapped_size, 0x0100);
        assert_eq!(plan.aligned_size, 0x1000);
        assert_eq!(plan.zero_fill_size, 0);
        assert_eq!(plan.alignment_padding_size, 0x0f00);
    }

    #[test]
    fn rejects_writable_executable_section_in_image_mapping_plan() {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let section = 0x80 + 4 + 20 + 0x00f0;
        data[section + 36..section + 40].copy_from_slice(&0xe000_0020_u32.to_le_bytes());
        assert!(parse_pe(&data).unwrap_err().contains("violating W^X"));
    }

    #[test]
    fn plans_uninitialized_sections_without_file_copy() {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let optional = 0x80 + 4 + 20;
        let section = 0x80 + 4 + 20 + 0x00f0;
        data[optional + 16..optional + 20].copy_from_slice(&0_u32.to_le_bytes());
        data[section + 8..section + 12].copy_from_slice(&0x0200_u32.to_le_bytes());
        data[section + 16..section + 20].copy_from_slice(&0_u32.to_le_bytes());
        data[section + 20..section + 24].copy_from_slice(&0_u32.to_le_bytes());
        let info = parse_pe(&data).expect("valid uninitialized data section");
        let plan = &info.image_layout.sections[0];
        assert_eq!(plan.raw_file_offset, None);
        assert_eq!(plan.raw_size, 0);
        assert_eq!(plan.copy_size, 0);
        assert_eq!(plan.mapped_size, 0x0200);
        assert_eq!(plan.zero_fill_size, 0x0200);
        assert_eq!(plan.alignment_padding_size, 0x0e00);
    }

    #[test]
    fn rejects_dir64_relocation_into_raw_file_alignment_padding() {
        let mut data = make_pe_with_base_relocations();
        data[0x248..0x24a].copy_from_slice(&0xa180_u16.to_le_bytes());
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("outside mapped image data")
        );
    }

    #[test]
    fn rejects_export_address_into_raw_file_alignment_padding() {
        let mut data = make_pe_with_exports();
        let section = 0x80 + 4 + 20 + 0x00f0;
        data[section + 8..section + 12].copy_from_slice(&0x0180_u32.to_le_bytes());
        data[0x280..0x284].copy_from_slice(&0x1180_u32.to_le_bytes());
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("outside a mapped image section")
        );
    }

    #[test]
    fn parses_dir64_and_absolute_base_relocations() {
        let info =
            parse_pe(&make_pe_with_base_relocations()).expect("valid PE base relocation directory");
        assert_eq!(info.base_relocations.len(), 2);
        assert_eq!(
            info.base_relocations[0],
            PeBaseRelocation {
                page_rva: 0x1000,
                offset: 0x018,
                target_rva: Some(0x1018),
                kind: PeRelocationKind::Dir64,
            }
        );
        assert_eq!(
            info.base_relocations[1],
            PeBaseRelocation {
                page_rva: 0x1000,
                offset: 0x010,
                target_rva: None,
                kind: PeRelocationKind::Absolute,
            }
        );
    }

    #[test]
    fn applies_positive_dir64_relocation_delta_and_ignores_absolute_padding() {
        let mut image = vec![0_u8; 0x2000];
        image[0x1018..0x1020].copy_from_slice(&0x1_4000_1234_u64.to_le_bytes());
        let relocations = [
            PeBaseRelocation {
                page_rva: 0x1000,
                offset: 0x018,
                target_rva: Some(0x1018),
                kind: PeRelocationKind::Dir64,
            },
            PeBaseRelocation {
                page_rva: 0x1000,
                offset: 0x010,
                target_rva: None,
                kind: PeRelocationKind::Absolute,
            },
        ];

        let count =
            apply_pe32_plus_relocations(&mut image, &relocations, 0x1_8000_0000, 0x1_4000_0000)
                .expect("apply positive DIR64 delta");

        assert_eq!(count, 1);
        assert_eq!(
            u64::from_le_bytes(image[0x1018..0x1020].try_into().unwrap()),
            0x1_8000_1234
        );
    }

    #[test]
    fn applies_negative_dir64_relocation_delta() {
        let mut image = vec![0_u8; 0x2000];
        image[0x1018..0x1020].copy_from_slice(&0x1_4000_1234_u64.to_le_bytes());
        let relocation = PeBaseRelocation {
            page_rva: 0x1000,
            offset: 0x018,
            target_rva: Some(0x1018),
            kind: PeRelocationKind::Dir64,
        };

        apply_pe32_plus_relocations(&mut image, &[relocation], 0x1_3000_0000, 0x1_4000_0000)
            .expect("apply negative DIR64 delta");

        assert_eq!(
            u64::from_le_bytes(image[0x1018..0x1020].try_into().unwrap()),
            0x1_3000_1234
        );
    }

    #[test]
    fn rejects_dir64_overflow_without_partially_modifying_image() {
        let mut image = vec![0_u8; 0x2000];
        image[0x1018..0x1020].copy_from_slice(&0x100_u64.to_le_bytes());
        image[0x1020..0x1028].copy_from_slice(&u64::MAX.to_le_bytes());
        let original = image.clone();
        let relocations = [
            PeBaseRelocation {
                page_rva: 0x1000,
                offset: 0x018,
                target_rva: Some(0x1018),
                kind: PeRelocationKind::Dir64,
            },
            PeBaseRelocation {
                page_rva: 0x1000,
                offset: 0x020,
                target_rva: Some(0x1020),
                kind: PeRelocationKind::Dir64,
            },
        ];

        let error =
            apply_pe32_plus_relocations(&mut image, &relocations, 0x1_4000_0001, 0x1_4000_0000)
                .expect_err("overflow must reject the complete relocation batch");

        assert!(error.contains("overflows the address space"));
        assert_eq!(image, original);
    }

    #[test]
    fn rejects_dir64_underflow_without_modifying_image() {
        let mut image = vec![0_u8; 0x2000];
        image[0x1018..0x1020].copy_from_slice(&0x20_u64.to_le_bytes());
        let original = image.clone();
        let relocation = PeBaseRelocation {
            page_rva: 0x1000,
            offset: 0x018,
            target_rva: Some(0x1018),
            kind: PeRelocationKind::Dir64,
        };

        let error =
            apply_pe32_plus_relocations(&mut image, &[relocation], 0x1_3000_0000, 0x1_4000_0000)
                .expect_err("underflow must be rejected");

        assert!(error.contains("overflows the address space"));
        assert_eq!(image, original);
    }

    #[test]
    fn rejects_dir64_target_outside_image_and_overlapping_targets() {
        let mut image = vec![0_u8; 0x2000];
        let outside = PeBaseRelocation {
            page_rva: 0x1000,
            offset: 0xffc,
            target_rva: Some(0x1ffc),
            kind: PeRelocationKind::Dir64,
        };
        let error =
            apply_pe32_plus_relocations(&mut image, &[outside], 0x1_4000_0001, 0x1_4000_0000)
                .expect_err("out-of-range target must be rejected");
        assert!(error.contains("exceeds the mapped image"));

        let overlapping = [
            PeBaseRelocation {
                page_rva: 0x1000,
                offset: 0x018,
                target_rva: Some(0x1018),
                kind: PeRelocationKind::Dir64,
            },
            PeBaseRelocation {
                page_rva: 0x1000,
                offset: 0x01c,
                target_rva: Some(0x101c),
                kind: PeRelocationKind::Dir64,
            },
        ];
        let error =
            apply_pe32_plus_relocations(&mut image, &overlapping, 0x1_4000_0001, 0x1_4000_0000)
                .expect_err("overlapping relocation targets must be rejected");
        assert!(error.contains("targets overlap"));
    }

    #[test]
    fn rejects_non_dir64_types_and_missing_relocation_data_for_moved_image() {
        let mut image = vec![0_u8; 0x2000];
        let highlow = PeBaseRelocation {
            page_rva: 0x1000,
            offset: 0x018,
            target_rva: Some(0x1018),
            kind: PeRelocationKind::HighLow,
        };
        let error =
            apply_pe32_plus_relocations(&mut image, &[highlow], 0x1_4000_0001, 0x1_4000_0000)
                .expect_err("PE32 HIGHLOW must not be applied to a PE32+ image");
        assert!(error.contains("HIGHLOW"));

        let error = apply_pe32_plus_relocations(&mut image, &[], 0x1_4000_0001, 0x1_4000_0000)
            .expect_err("an image moved without relocations must be rejected");
        assert!(error.contains("no usable base relocations"));
    }

    #[test]
    fn plans_read_only_headers_executable_code_writable_data_and_inaccessible_gaps() {
        let page_size = 0x1000_usize;
        let layout = PeImageLayout {
            preferred_image_base: 0x1_4000_0000,
            entry_point_rva: Some(0x1000),
            image_size: 0x5000,
            headers_size: 0x0200,
            section_alignment: 0x1000,
            file_alignment: 0x0200,
            sections: vec![
                PeSectionImagePlan {
                    index: 0,
                    virtual_address: 0x1000,
                    virtual_size: 0x0800,
                    raw_file_offset: Some(0x0200),
                    raw_size: 0x0800,
                    copy_size: 0x0800,
                    mapped_size: 0x0800,
                    aligned_size: 0x1000,
                    zero_fill_size: 0,
                    alignment_padding_size: 0x0800,
                    readable: true,
                    writable: false,
                    executable: true,
                },
                PeSectionImagePlan {
                    index: 1,
                    virtual_address: 0x3000,
                    virtual_size: 0x0600,
                    raw_file_offset: Some(0x0a00),
                    raw_size: 0x0600,
                    copy_size: 0x0600,
                    mapped_size: 0x0600,
                    aligned_size: 0x1000,
                    zero_fill_size: 0,
                    alignment_padding_size: 0x0a00,
                    readable: true,
                    writable: true,
                    executable: false,
                },
            ],
        };

        let pages = build_page_protection_plan(&layout, page_size)
            .expect("create a non-WX page protection plan");

        assert_eq!(pages.len(), 5);
        assert_eq!(
            pages[0],
            PePageProtection {
                mapped: true,
                readable: true,
                writable: false,
                executable: false,
            }
        );
        assert!(pages[1].mapped && pages[1].readable && pages[1].executable);
        assert!(!pages[1].writable);
        assert_eq!(pages[2], PePageProtection::default());
        assert!(pages[3].mapped && pages[3].readable && pages[3].writable);
        assert!(!pages[3].executable);
        assert_eq!(pages[4], PePageProtection::default());
    }

    #[test]
    fn rejects_wx_when_distinct_sections_share_one_host_page() {
        let layout = PeImageLayout {
            preferred_image_base: 0x1_4000_0000,
            entry_point_rva: None,
            image_size: 0x2000,
            headers_size: 0x0200,
            section_alignment: 0x0200,
            file_alignment: 0x0200,
            sections: vec![
                PeSectionImagePlan {
                    index: 0,
                    virtual_address: 0x0200,
                    virtual_size: 0x0200,
                    raw_file_offset: None,
                    raw_size: 0,
                    copy_size: 0,
                    mapped_size: 0x0200,
                    aligned_size: 0x0200,
                    zero_fill_size: 0x0200,
                    alignment_padding_size: 0,
                    readable: true,
                    writable: false,
                    executable: true,
                },
                PeSectionImagePlan {
                    index: 1,
                    virtual_address: 0x0400,
                    virtual_size: 0x0200,
                    raw_file_offset: None,
                    raw_size: 0,
                    copy_size: 0,
                    mapped_size: 0x0200,
                    aligned_size: 0x0200,
                    zero_fill_size: 0x0200,
                    alignment_padding_size: 0,
                    readable: true,
                    writable: true,
                    executable: false,
                },
            ],
        };

        let error = build_page_protection_plan(&layout, 0x1000)
            .expect_err("shared executable/writable page must fail W^X");
        assert!(error.contains("violating W^X"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn applies_read_only_rx_and_rw_permissions_without_executing_image() {
        let page_size = system_page_size().expect("host page size");
        let page_size_u32 = u32::try_from(page_size).expect("page size fits in PE layout");
        let image_size = page_size_u32
            .checked_mul(4)
            .expect("four pages fit in PE layout");
        let layout = PeImageLayout {
            preferred_image_base: 0x1_4000_0000,
            entry_point_rva: Some(page_size_u32 * 2),
            image_size,
            headers_size: 0x0200,
            section_alignment: page_size_u32,
            file_alignment: 0x0200,
            sections: vec![
                PeSectionImagePlan {
                    index: 0,
                    virtual_address: page_size_u32 * 2,
                    virtual_size: page_size_u32,
                    raw_file_offset: None,
                    raw_size: 0,
                    copy_size: 0,
                    mapped_size: page_size_u32,
                    aligned_size: page_size_u32,
                    zero_fill_size: page_size_u32,
                    alignment_padding_size: 0,
                    readable: true,
                    writable: false,
                    executable: true,
                },
                PeSectionImagePlan {
                    index: 1,
                    virtual_address: page_size_u32 * 3,
                    virtual_size: page_size_u32,
                    raw_file_offset: None,
                    raw_size: 0,
                    copy_size: 0,
                    mapped_size: page_size_u32,
                    aligned_size: page_size_u32,
                    zero_fill_size: page_size_u32,
                    alignment_padding_size: 0,
                    readable: true,
                    writable: true,
                    executable: false,
                },
            ],
        };
        let pages = build_page_protection_plan(&layout, page_size).expect("build page permissions");
        let mut mapping = MappedPeImage::new(image_size as usize).expect("allocate PE pages");

        mapping
            .apply_page_protections(&pages, page_size)
            .expect("apply per-page permissions");

        let memory_maps =
            std::fs::read_to_string("/proc/self/maps").expect("Linux memory map is available");
        let permissions_for = |address: usize| {
            memory_maps
                .lines()
                .find_map(|line| {
                    let mut fields = line.split_whitespace();
                    let range = fields.next()?;
                    let permissions = fields.next()?;
                    let (start, end) = range.split_once('-')?;
                    let start = usize::from_str_radix(start, 16).ok()?;
                    let end = usize::from_str_radix(end, 16).ok()?;
                    (address >= start && address < end).then_some(permissions.to_owned())
                })
                .expect("mapping address appears in /proc/self/maps")
        };
        let base = mapping.address.as_ptr() as usize;

        assert!(permissions_for(base).starts_with("r--"));
        assert!(permissions_for(base + page_size).starts_with("---"));
        assert!(permissions_for(base + page_size * 2).starts_with("r-x"));
        assert!(permissions_for(base + page_size * 3).starts_with("rw-"));
    }

    #[test]
    fn rejects_base_relocation_block_smaller_than_header() {
        let mut data = make_pe_with_base_relocations();
        data[0x244..0x248].copy_from_slice(&4_u32.to_le_bytes());
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("smaller than its header")
        );
    }

    #[test]
    fn rejects_base_relocation_block_with_invalid_alignment() {
        let mut data = make_pe_with_base_relocations();
        data[0x244..0x248].copy_from_slice(&10_u32.to_le_bytes());
        assert!(parse_pe(&data).unwrap_err().contains("not DWORD-aligned"));
    }

    #[test]
    fn rejects_base_relocation_page_rva_outside_image() {
        let mut data = make_pe_with_base_relocations();
        data[0x240..0x244].copy_from_slice(&0x2000_u32.to_le_bytes());
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("PageRVA is outside SizeOfImage")
        );
    }

    #[test]
    fn rejects_dir64_relocation_target_outside_mapped_sections() {
        let mut data = make_pe_with_base_relocations();
        data[0x248..0x24a].copy_from_slice(&0xaff8_u16.to_le_bytes());
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("outside mapped image data")
        );
    }

    #[test]
    fn rejects_unsupported_base_relocation_type_for_x64() {
        let mut data = make_pe_with_base_relocations();
        data[0x248..0x24a].copy_from_slice(&0x3018_u16.to_le_bytes());
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("unsupported PE base-relocation type 3")
        );
    }

    #[test]
    fn parses_named_ordinal_only_and_forwarded_exports() {
        let info = parse_pe(&make_pe_with_exports()).expect("valid PE with exports");
        assert_eq!(info.exports.len(), 2);
        assert_eq!(info.exports[0].ordinal, 1);
        assert_eq!(info.exports[0].names, vec!["AcerisEntry"]);
        assert_eq!(info.exports[0].target, PeExportTarget::Address(0x1180));
        assert_eq!(info.exports[1].ordinal, 2);
        assert!(info.exports[1].names.is_empty());
        assert_eq!(
            info.exports[1].target,
            PeExportTarget::Forwarder("KERNEL32.Sleep".to_owned())
        );
    }

    #[test]
    fn rejects_export_name_with_out_of_range_ordinal_index() {
        let mut data = make_pe_with_exports();
        data[0x28c..0x28e].copy_from_slice(&2_u16.to_le_bytes());
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("references invalid function index")
        );
    }

    #[test]
    fn rejects_export_function_outside_mapped_sections() {
        let mut data = make_pe_with_exports();
        data[0x280..0x284].copy_from_slice(&0x3000_u32.to_le_bytes());
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("outside a mapped image section")
        );
    }

    #[test]
    fn rejects_forwarder_without_terminator_inside_export_directory() {
        let mut data = make_pe_with_exports();
        data[0x2d0..0x340].fill(b'X');
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("not terminated inside the export directory")
        );
    }

    #[test]
    fn rejects_export_directory_smaller_than_its_header() {
        let mut data = make_pe_with_exports();
        let optional = 0x80 + 4 + 20;
        let export_size = optional + 112 + 4;
        data[export_size..export_size + 4].copy_from_slice(&39_u32.to_le_bytes());
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("smaller than IMAGE_EXPORT_DIRECTORY")
        );
    }

    #[test]
    fn parses_named_and_ordinal_imports() {
        let info = parse_pe(&make_pe_with_imports()).expect("valid PE with imports");
        assert_eq!(info.imports.len(), 1);
        assert_eq!(info.imports[0].library, "KERNEL32.dll");
        assert_eq!(
            info.imports[0].symbols,
            vec![
                PeImportSymbol::Name {
                    hint: 3,
                    name: "CreateFileW".to_owned(),
                },
                PeImportSymbol::Ordinal(7),
            ]
        );
    }

    #[test]
    fn falls_back_to_first_thunk_when_original_first_thunk_is_zero() {
        let mut data = make_pe_with_imports();
        let descriptor = 0x240;
        data[descriptor..descriptor + 4].copy_from_slice(&0_u32.to_le_bytes());
        let thunk_data = data[0x280..0x298].to_vec();
        data[0x2b0..0x2c8].copy_from_slice(&thunk_data);
        let info = parse_pe(&data).expect("valid PE using FirstThunk as lookup table");
        assert_eq!(info.imports[0].symbols.len(), 2);
    }

    #[test]
    fn rejects_import_descriptor_table_without_null_terminator() {
        let mut data = make_pe_with_imports();
        let optional = 0x80 + 4 + 20;
        let import_directory_size = optional + 112 + 12;
        data[import_directory_size..import_directory_size + 4]
            .copy_from_slice(&20_u32.to_le_bytes());
        assert!(parse_pe(&data).unwrap_err().contains("no null terminator"));
    }

    #[test]
    fn rejects_import_name_rvas_without_file_backing() {
        let mut data = make_pe_with_imports();
        let descriptor_name = 0x240 + 12;
        data[descriptor_name..descriptor_name + 4].copy_from_slice(&0x3000_u32.to_le_bytes());
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("RVA is not backed by file data")
        );
    }

    #[test]
    fn parses_64_bit_windows_gui_executable() {
        let info = parse_pe(&make_pe(0x8664, 0x020b, 2, 0x0002)).expect("valid PE");
        assert_eq!(info.machine, Machine::X86_64);
        assert_eq!(info.format, PeFormat::Pe32Plus);
        assert_eq!(info.subsystem, Subsystem::WindowsGui);
        assert_eq!(info.sections, 1);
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

    #[test]
    fn maps_rva_to_header_and_section_file_offsets() {
        let section = PeSection {
            virtual_size: 0x300,
            virtual_address: 0x1000,
            raw_size: 0x200,
            raw_pointer: 0x400,
            characteristics: 0x6000_0020,
        };

        assert_eq!(
            rva_to_file_offset(0x100, 0x20, 0x800, 0x200, &[section]).unwrap(),
            0x100
        );
        assert_eq!(
            rva_to_file_offset(0x1040, 0x10, 0x800, 0x200, &[section]).unwrap(),
            0x440
        );
        assert!(rva_to_file_offset(0x1200, 0x10, 0x800, 0x200, &[section]).is_err());
    }

    #[test]
    fn rejects_section_raw_data_outside_the_file() {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let section = 0x80 + 4 + 20 + 0x00f0;
        data[section + 20..section + 24].copy_from_slice(&0x0010_0000_u32.to_le_bytes());
        assert!(parse_pe(&data).unwrap_err().contains("raw-data range"));
    }

    #[test]
    fn rejects_data_directories_outside_file_backed_sections() {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let optional = 0x80 + 4 + 20;
        data[optional + 112..optional + 116].copy_from_slice(&0x5000_u32.to_le_bytes());
        data[optional + 116..optional + 120].copy_from_slice(&0x20_u32.to_le_bytes());
        assert!(parse_pe(&data).unwrap_err().contains("data directory 0"));
    }

    #[test]
    fn rejects_virtual_section_overlap() {
        let mut data = make_pe(0x8664, 0x020b, 2, 0x0002);
        let pe = 0x80;
        let coff = pe + 4;
        let optional_size = 0x00f0;
        let section_table = coff + 20 + optional_size;
        let second = section_table + 40;
        data[coff + 2..coff + 4].copy_from_slice(&2_u16.to_le_bytes());
        let first_section = data[section_table..section_table + 40].to_vec();
        data.resize(0x600, 0);
        data[second..second + 40].copy_from_slice(&first_section);
        data[second + 20..second + 24].copy_from_slice(&0x0400_u32.to_le_bytes());
        assert!(
            parse_pe(&data)
                .unwrap_err()
                .contains("overlaps another virtual section")
        );
    }
}
