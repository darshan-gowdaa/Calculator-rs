use flate2::{
    Compression, Crc,
    write::{DeflateEncoder, GzEncoder, ZlibEncoder},
};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

const MAX_BINARY_SIZE: u64 = 64 * 1024 * 1024;
const TRAILER_MAGIC: &[u8; 8] = b"CRSPKG01";
const BUNDLE_MAGIC: &[u8; 8] = b"CRSBUND1";

fn repo_root() -> Result<PathBuf, String> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .and_then(|p| p.parent())
        .map(Path::to_path_buf)
        .ok_or_else(|| "Could not locate repository root".to_owned())
}

fn read_version(root: &Path) -> Result<String, String> {
    let cargo = fs::read_to_string(root.join("Cargo.toml")).map_err(|e| e.to_string())?;
    for line in cargo.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("version")
            && let Some(eq) = rest.trim_start().strip_prefix('=')
        {
            let value = eq.trim().trim_matches('"');
            if !value.is_empty() {
                return Ok(value.to_owned());
            }
        }
    }
    Err("Could not determine package version from Cargo.toml".into())
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn collect_dir(dir: &Path, prefix: &str, out: &mut Vec<(String, Vec<u8>)>) -> Result<(), String> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if path.is_dir() {
            collect_dir(&path, &rel, out)?;
        } else if path.is_file() {
            let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            out.push((rel, bytes));
        }
    }
    Ok(())
}

/// Minimal pure-Rust ZIP writer (Deflate, DOS compatibility) for release archives.
fn write_zip(dest: &Path, entries: &[(&str, &[u8])]) -> Result<(), String> {
    let mut out = Vec::new();
    struct Central {
        name: Vec<u8>,
        crc: u32,
        comp_size: u32,
        uncomp_size: u32,
        offset: u32,
        method: u16,
    }
    let mut central = Vec::with_capacity(entries.len());

    for &(name, data) in entries {
        let mut crc_hasher = Crc::new();
        crc_hasher.update(data);
        let crc = crc_hasher.sum();

        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
        encoder.write_all(data).map_err(|e| e.to_string())?;
        let compressed = encoder.finish().map_err(|e| e.to_string())?;

        let (method, payload) = if compressed.len() < data.len() {
            (8u16, compressed)
        } else {
            (0u16, data.to_vec())
        };

        let offset = u32::try_from(out.len()).map_err(|_| "ZIP exceeds 4 GiB limit")?;
        let name_bytes = name.as_bytes();
        let name_len = u16::try_from(name_bytes.len()).map_err(|_| "ZIP entry path too long")?;
        let comp_size =
            u32::try_from(payload.len()).map_err(|_| "Compressed ZIP entry exceeds 4 GiB")?;
        let uncomp_size = u32::try_from(data.len()).map_err(|_| "ZIP entry exceeds 4 GiB")?;
        // Local file header
        out.extend_from_slice(&0x04034b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&comp_size.to_le_bytes());
        out.extend_from_slice(&uncomp_size.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(&payload);

        central.push(Central {
            name: name_bytes.to_vec(),
            crc,
            comp_size,
            uncomp_size,
            offset,
            method,
        });
    }

    let cd_offset = u32::try_from(out.len()).map_err(|_| "ZIP central directory exceeds 4 GiB")?;
    for entry in &central {
        let name_len = u16::try_from(entry.name.len()).map_err(|_| "ZIP entry path too long")?;
        out.extend_from_slice(&0x02014b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&entry.method.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&entry.crc.to_le_bytes());
        out.extend_from_slice(&entry.comp_size.to_le_bytes());
        out.extend_from_slice(&entry.uncomp_size.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&entry.offset.to_le_bytes());
        out.extend_from_slice(&entry.name);
    }
    let cd_size = u32::try_from(out.len()).map_err(|_| "ZIP exceeds 4 GiB limit")? - cd_offset;
    let count = u16::try_from(central.len()).map_err(|_| "Too many ZIP entries")?;
    out.extend_from_slice(&0x06054b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());

    fs::write(dest, out).map_err(|e| e.to_string())
}

/// Minimal pure-Rust POSIX ustar tar.gz writer for Linux & macOS bundles.
fn write_tar_gz(dest: &Path, entries: &[(&str, &[u8], u32)]) -> Result<(), String> {
    let mut tar = Vec::new();
    for &(path, data, mode) in entries {
        let mut header = [0u8; 512];
        let name_bytes = path.as_bytes();
        if name_bytes.len() > 100 {
            let split = path
                .match_indices('/')
                .map(|(i, _)| i)
                .find(|&i| i <= 155 && (name_bytes.len() - i - 1) <= 100)
                .ok_or_else(|| format!("Tar path too long: {path}"))?;
            let (prefix, rest) = name_bytes.split_at(split);
            let name = &rest[1..];
            header[..name.len()].copy_from_slice(name);
            header[345..345 + prefix.len()].copy_from_slice(prefix);
        } else {
            header[..name_bytes.len()].copy_from_slice(name_bytes);
        }
        let write_octal = |slot: &mut [u8], val: u64| {
            let s = format!("{:0width$o}\0", val, width = slot.len() - 1);
            slot.copy_from_slice(&s.as_bytes()[..slot.len()]);
        };
        write_octal(&mut header[100..108], u64::from(mode));
        write_octal(&mut header[108..116], 0);
        write_octal(&mut header[116..124], 0);
        write_octal(&mut header[124..136], data.len() as u64);
        write_octal(&mut header[136..148], 0);
        header[148..156].fill(b' ');
        header[156] = b'0';
        header[257..263].copy_from_slice(b"ustar\0");
        header[263..265].copy_from_slice(b"00");
        let sum: u32 = header.iter().map(|&b| u32::from(b)).sum();
        let sum_str = format!("{sum:06o}\0 ");
        header[148..156].copy_from_slice(sum_str.as_bytes());
        tar.extend_from_slice(&header);
        tar.extend_from_slice(data);
        let rem = data.len() % 512;
        if rem != 0 {
            tar.resize(tar.len() + (512 - rem), 0);
        }
    }
    tar.resize(tar.len() + 1024, 0);

    let file = fs::File::create(dest).map_err(|e| e.to_string())?;
    let mut gz = GzEncoder::new(file, Compression::best());
    gz.write_all(&tar).map_err(|e| e.to_string())?;
    gz.finish().map_err(|e| e.to_string())?;
    Ok(())
}

fn build_setup_bundle(version: &str, entries: &[(&str, &[u8])]) -> Result<Vec<u8>, String> {
    let mut raw = Vec::new();
    raw.extend_from_slice(BUNDLE_MAGIC);
    let ver_bytes = version.as_bytes();
    let ver_len = u16::try_from(ver_bytes.len()).map_err(|_| "Version string too long")?;
    let entry_count = u32::try_from(entries.len()).map_err(|_| "Too many bundle entries")?;
    raw.extend_from_slice(&ver_len.to_le_bytes());
    raw.extend_from_slice(ver_bytes);
    raw.extend_from_slice(&entry_count.to_le_bytes());
    for &(rel, data) in entries {
        let p = rel.as_bytes();
        let path_len = u16::try_from(p.len()).map_err(|_| "Bundle path too long")?;
        let data_len = u64::try_from(data.len()).map_err(|_| "Bundle entry too large")?;
        raw.extend_from_slice(&path_len.to_le_bytes());
        raw.extend_from_slice(p);
        raw.extend_from_slice(&data_len.to_le_bytes());
        raw.extend_from_slice(data);
    }
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&raw).map_err(|e| e.to_string())?;
    encoder.finish().map_err(|e| e.to_string())
}

fn package_windows(
    root: &Path,
    out_dir: &Path,
    binary: &Path,
    version: &str,
    skip_setup: bool,
) -> Result<(), String> {
    let bin_bytes = fs::read(binary).map_err(|e| format!("Read {}: {e}", binary.display()))?;
    if bin_bytes.len() as u64 > MAX_BINARY_SIZE {
        return Err("Executable exceeds the 64 MiB self-update limit".into());
    }
    if !bin_bytes.starts_with(b"MZ") || bin_bytes.len() < 0x44 {
        return Err("Not a valid Windows PE executable".into());
    }
    let pe_off_bytes: [u8; 4] = bin_bytes
        .get(0x3c..0x40)
        .and_then(|s| s.try_into().ok())
        .ok_or("Not a valid Windows PE executable")?;
    let pe_off = u32::from_le_bytes(pe_off_bytes) as usize;
    let machine_bytes: [u8; 2] = pe_off
        .checked_add(4)
        .and_then(|start| {
            start
                .checked_add(2)
                .and_then(|end| bin_bytes.get(start..end))
        })
        .and_then(|s| s.try_into().ok())
        .ok_or("Truncated PE header")?;
    let machine = u16::from_le_bytes(machine_bytes);
    let arch = match machine {
        0x8664 => "x86_64",
        0xAA64 => "aarch64",
        other => return Err(format!("Unsupported Windows PE machine 0x{other:04x}")),
    };

    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let asset_name = format!("calculator-rs-windows-{arch}.exe");
    let asset_path = out_dir.join(&asset_name);
    fs::write(&asset_path, &bin_bytes).map_err(|e| e.to_string())?;

    let readme = fs::read(root.join("README.md")).map_err(|e| e.to_string())?;
    let license = fs::read(root.join("LICENSE")).map_err(|e| e.to_string())?;
    let changelog = fs::read(root.join("CHANGELOG.md")).map_err(|e| e.to_string())?;
    let ico = fs::read(root.join("assets/calculator-rs.ico")).map_err(|e| e.to_string())?;
    let mut licenses = Vec::new();
    collect_dir(&root.join("licenses"), "licenses", &mut licenses)?;

    let mut zip_entries: Vec<(String, Vec<u8>)> = vec![
        (asset_name.clone(), bin_bytes.clone()),
        ("README.md".into(), readme),
        ("LICENSE".into(), license.clone()),
        ("CHANGELOG.md".into(), changelog),
    ];
    zip_entries.extend(licenses.clone());
    let zip_refs: Vec<(&str, &[u8])> = zip_entries
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .collect();
    let zip_name = format!("calculator-rs-v{version}-windows-{arch}.zip");
    let zip_path = out_dir.join(&zip_name);
    write_zip(&zip_path, &zip_refs)?;

    let mut checksum_targets = vec![asset_path, zip_path];

    if !skip_setup {
        let setup_manifest = root.join("tools/setup/Cargo.toml");
        let target_triple = if arch == "aarch64" {
            "aarch64-pc-windows-msvc"
        } else {
            "x86_64-pc-windows-msvc"
        };
        let status = Command::new("cargo")
            .args(["build", "--release", "--locked", "--manifest-path"])
            .arg(&setup_manifest)
            .args(["--target", target_triple])
            .status()
            .map_err(|e| format!("Failed running cargo for tools/setup: {e}"))?;
        if !status.success() {
            return Err("Building calculator-rs-setup stub failed".into());
        }
        let stub_path = root
            .join("tools/setup/target")
            .join(target_triple)
            .join("release/calculator-rs-setup.exe");
        let stub_bytes =
            fs::read(&stub_path).map_err(|e| format!("Read {}: {e}", stub_path.display()))?;

        let mut bundle_entries: Vec<(String, Vec<u8>)> = vec![
            ("bin/calculator-rs.exe".into(), bin_bytes),
            ("calculator-rs-LICENSE.txt".into(), license),
            ("data/theme.ico".into(), ico),
        ];
        bundle_entries.extend(licenses);
        let bundle_refs: Vec<(&str, &[u8])> = bundle_entries
            .iter()
            .map(|(n, b)| (n.as_str(), b.as_slice()))
            .collect();
        let compressed_bundle = build_setup_bundle(version, &bundle_refs)?;

        let setup_name = format!("calculator-rs-v{version}-windows-{arch}-setup.exe");
        let setup_path = out_dir.join(&setup_name);
        let mut setup_out = Vec::with_capacity(stub_bytes.len() + compressed_bundle.len() + 16);
        setup_out.extend_from_slice(&stub_bytes);
        setup_out.extend_from_slice(&compressed_bundle);
        setup_out.extend_from_slice(&(compressed_bundle.len() as u64).to_le_bytes());
        setup_out.extend_from_slice(TRAILER_MAGIC);
        fs::write(&setup_path, setup_out).map_err(|e| e.to_string())?;
        checksum_targets.push(setup_path);
    }

    let mut sums = String::new();
    for path in &checksum_targets {
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        let name = path
            .file_name()
            .ok_or("Missing packaged asset filename")?
            .to_string_lossy();
        sums.push_str(&format!("{}  {name}\n", sha256_hex(&bytes)));
    }
    fs::write(out_dir.join("SHA256SUMS"), sums).map_err(|e| e.to_string())?;
    println!(
        "Packaged calculator-rs v{version} for Windows {arch} in {}",
        out_dir.display()
    );
    Ok(())
}

fn package_unix(
    root: &Path,
    out_dir: &Path,
    binary: &Path,
    version: &str,
    platform: &str,
) -> Result<(), String> {
    let bin_bytes = fs::read(binary).map_err(|e| format!("Read {}: {e}", binary.display()))?;
    if bin_bytes.len() as u64 > MAX_BINARY_SIZE {
        return Err("Executable exceeds the 64 MiB self-update limit".into());
    }
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let raw_name = format!("calculator-rs-{platform}");
    let raw_path = out_dir.join(&raw_name);
    fs::write(&raw_path, &bin_bytes).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&raw_path, fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }

    let folder = format!("calculator-rs-v{version}-{platform}");
    let readme = fs::read(root.join("README.md")).map_err(|e| e.to_string())?;
    let license = fs::read(root.join("LICENSE")).map_err(|e| e.to_string())?;
    let changelog = fs::read(root.join("CHANGELOG.md")).map_err(|e| e.to_string())?;
    let mut licenses = Vec::new();
    collect_dir(&root.join("licenses"), "licenses", &mut licenses)?;

    let mut tar_items: Vec<(String, Vec<u8>, u32)> = vec![
        (format!("{folder}/calculator-rs"), bin_bytes.clone(), 0o755),
        (format!("{folder}/README.md"), readme, 0o644),
        (format!("{folder}/LICENSE"), license, 0o644),
        (format!("{folder}/CHANGELOG.md"), changelog, 0o644),
    ];
    for (rel, data) in &licenses {
        tar_items.push((format!("{folder}/{rel}"), data.clone(), 0o644));
    }

    if platform.starts_with("linux-") {
        tar_items.push((
            format!("{folder}/calculator-rs.desktop"),
            fs::read(root.join("assets/calculator-rs.desktop")).map_err(|e| e.to_string())?,
            0o644,
        ));
        tar_items.push((
            format!("{folder}/calculator-rs.png"),
            fs::read(root.join("assets/calculator-rs.png")).map_err(|e| e.to_string())?,
            0o644,
        ));
    } else if platform.starts_with("macos-") {
        let app_root = format!("{folder}/calculator-rs.app/Contents");
        let plist = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\"><dict>\n\
<key>CFBundleName</key><string>calculator-rs</string>\n\
<key>CFBundleIdentifier</key><string>local.calculator-rs.desktop</string>\n\
<key>CFBundleExecutable</key><string>calculator-rs</string>\n\
<key>CFBundleIconFile</key><string>calculator-rs.png</string>\n\
<key>CFBundlePackageType</key><string>APPL</string>\n\
<key>CFBundleShortVersionString</key><string>{version}</string>\n\
<key>NSHighResolutionCapable</key><true/>\n\
</dict></plist>\n"
        );
        tar_items.push((format!("{app_root}/MacOS/calculator-rs"), bin_bytes, 0o755));
        tar_items.push((format!("{app_root}/Info.plist"), plist.into_bytes(), 0o644));
        tar_items.push((
            format!("{app_root}/Resources/calculator-rs.png"),
            fs::read(root.join("assets/calculator-rs.png")).map_err(|e| e.to_string())?,
            0o644,
        ));
        for (rel, data) in &licenses {
            tar_items.push((format!("{app_root}/Resources/{rel}"), data.clone(), 0o644));
        }
    }

    let tar_refs: Vec<(&str, &[u8], u32)> = tar_items
        .iter()
        .map(|(p, b, m)| (p.as_str(), b.as_slice(), *m))
        .collect();
    let tar_name = format!("{folder}.tar.gz");
    let tar_path = out_dir.join(&tar_name);
    write_tar_gz(&tar_path, &tar_refs)?;

    let mut sums = String::new();
    for path in [&raw_path, &tar_path] {
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        let name = path
            .file_name()
            .ok_or("Missing packaged asset filename")?
            .to_string_lossy();
        sums.push_str(&format!("{}  {name}\n", sha256_hex(&bytes)));
    }
    fs::write(out_dir.join(format!("{folder}-SHA256SUMS")), sums).map_err(|e| e.to_string())?;
    println!(
        "Packaged calculator-rs v{version} for {platform} in {}",
        out_dir.display()
    );
    Ok(())
}

fn default_platform() -> &'static str {
    if cfg!(all(windows, target_arch = "x86_64")) {
        "windows-x86_64"
    } else if cfg!(all(windows, target_arch = "aarch64")) {
        "windows-aarch64"
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "linux-x86_64"
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        "linux-aarch64"
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "macos-aarch64"
    } else {
        "macos-x86_64"
    }
}

fn main() -> ExitCode {
    let run = (|| -> Result<(), String> {
        let root = repo_root()?;
        let version = read_version(&root)?;
        let args: Vec<String> = env::args().skip(1).collect();
        let mut out_dir = root.join("dist");
        let mut binary: Option<PathBuf> = None;
        let mut platform: Option<String> = None;
        let mut skip_setup = false;
        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "--output" => {
                    i += 1;
                    out_dir = PathBuf::from(args.get(i).ok_or("--output requires a path")?);
                }
                "--binary" => {
                    i += 1;
                    binary = Some(PathBuf::from(
                        args.get(i).ok_or("--binary requires a path")?,
                    ));
                }
                "--platform" => {
                    i += 1;
                    platform = Some(args.get(i).ok_or("--platform requires a name")?.clone());
                }
                "--skip-setup" => skip_setup = true,
                other => return Err(format!("Unknown argument: {other}")),
            }
            i += 1;
        }
        let platform = platform.unwrap_or_else(|| default_platform().to_owned());
        let binary = binary.unwrap_or_else(|| {
            let exe = if platform.starts_with("windows-") {
                "calculator-rs.exe"
            } else {
                "calculator-rs"
            };
            root.join("target/release").join(exe)
        });
        if platform.starts_with("windows-") {
            package_windows(&root, &out_dir, &binary, &version, skip_setup)
        } else {
            package_unix(&root, &out_dir, &binary, &version, &platform)
        }
    })();
    match run {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tar_gz_splits_long_paths_on_directory_boundary() {
        let dest =
            std::env::temp_dir().join(format!("calc-tar-test-{}.tar.gz", std::process::id()));
        let long_path = "calculator-rs-v0.1.0-macos-aarch64/calculator-rs.app/Contents/Resources/licenses/gpui-kit-material-color/material-color-utilities.txt";
        assert!(long_path.len() > 100);
        write_tar_gz(&dest, &[(long_path, b"license", 0o644)]).unwrap();
        let gz = fs::read(&dest).unwrap();
        let _ = fs::remove_file(&dest);
        let mut decoder = flate2::read::GzDecoder::new(&gz[..]);
        let mut tar = Vec::new();
        std::io::Read::read_to_end(&mut decoder, &mut tar).unwrap();
        let name = std::str::from_utf8(&tar[..100])
            .unwrap()
            .trim_end_matches('\0');
        let prefix = std::str::from_utf8(&tar[345..500])
            .unwrap()
            .trim_end_matches('\0');
        assert_eq!(format!("{prefix}/{name}"), long_path);
    }
}
