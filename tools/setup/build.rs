fn main() {
    #[cfg(windows)]
    {
        use std::{env, fs, path::PathBuf};
        let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
        let icon = manifest_dir
            .join("../../assets/calculator-rs.ico")
            .canonicalize()
            .expect("icon exists");
        let icon = icon.to_str().expect("UTF-8 icon path").replace('\\', "/");
        println!("cargo:rerun-if-changed=../../assets/calculator-rs.ico");
        let version = env!("CARGO_PKG_VERSION");
        let numbers = version.replace('.', ",");
        let rc = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("setup.rc");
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
            VALUE "FileDescription", "calculator-rs Setup"
            VALUE "CompanyName", "Darshan Gowda G S"
            VALUE "FileVersion", "{version}"
            VALUE "OriginalFilename", "calculator-rs-setup.exe"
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
        .expect("write setup rc");
        embed_resource::compile_for(&rc, ["calculator-rs-setup"], embed_resource::NONE)
            .manifest_optional()
            .expect("embed setup resources");
    }
}
