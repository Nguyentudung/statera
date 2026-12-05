fn main() {
    #[cfg(windows)]
    {
        use std::{env, fs, path::PathBuf};

        let version = env::var("CARGO_PKG_VERSION").expect("Cargo package version");
        let parts: Vec<u16> = version
            .split('.')
            .map(|part| part.parse().expect("numeric Windows version component"))
            .collect();
        assert!(
            parts.len() == 3,
            "Windows version must be major.minor.patch"
        );
        let resource = format!(
            r#"1 VERSIONINFO
FILEVERSION {0},{1},{2},0
PRODUCTVERSION {0},{1},{2},0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "FileDescription", "GeoGebraX desktop application\0"
      VALUE "FileVersion", "{3}\0"
      VALUE "InternalName", "geogebrax-desktop\0"
      VALUE "OriginalFilename", "geogebrax-desktop.exe\0"
      VALUE "ProductName", "GeoGebraX\0"
      VALUE "ProductVersion", "{3}\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#,
            parts[0], parts[1], parts[2], version
        );
        let path = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"))
            .join("geogebrax-version.rc");
        fs::write(&path, resource).expect("write Windows version resource");
        embed_resource::compile(&path, embed_resource::NONE)
            .manifest_required()
            .expect("compile Windows version resource");
    }
}
