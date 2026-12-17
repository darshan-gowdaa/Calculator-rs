fn main() {
    #[cfg(windows)]
    {
        use std::{env, fs, path::PathBuf};
        println!("cargo:rerun-if-changed=assets/calculator-rs.ico");
        let icon = PathBuf::from(
            env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR"),
        )
        .join("assets/calculator-rs.ico");
        let icon = icon
            .to_str()
            .expect("UTF-8 resource path")
            .replace('\\', "/");
        let version = env!("CARGO_PKG_VERSION");
        let numbers = version.replace('.', ",");
        let rc = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"))
            .join("calculator-rs.rc");
        fs::write(
            &rc,
            format!(
                r#"
1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {numbers},0
PRODUCTVERSION {numbers},0
FILEFLAGSMASK 0x3f
FILEOS 0x40004
FILETYPE 1
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "FileDescription", "calculator-rs"
            VALUE "CompanyName", "Darshan Gowda G S"
            VALUE "FileVersion", "{version}"
            VALUE "OriginalFilename", "calculator-rs.exe"
            VALUE "ProductName", "calculator-rs"
            VALUE "ProductVersion", "{version}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 1200
    END
END
"#
            ),
        )
        .expect("write Windows resources");
        embed_resource::compile_for(&rc, ["calculator-rs"], embed_resource::NONE)
            .manifest_optional()
            .expect("embed Windows resources");
    }
}
