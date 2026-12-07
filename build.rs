// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! Windows: the program's icon and version inside logbeamlink.exe (windres, from the MSYS2 toolchain; WINDRES can
//! name another one). Nothing is done for Linux.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=packaging/windows/logbeamlink.ico");
    println!("cargo:rerun-if-env-changed=WINDRES");
    // the package that builds the program (deb, rpm, aur): it says how to update
    println!("cargo:rerun-if-env-changed=LOGBEAMLINK_FORMATO");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let var = |n: &str| env::var(n).unwrap_or_default();
    let saida = PathBuf::from(var("OUT_DIR"));
    let ico = PathBuf::from(var("CARGO_MANIFEST_DIR")).join("packaging/windows/logbeamlink.ico");
    let ico = ico.to_string_lossy().replace('\\', "/");
    let (ma, mi, pa) = (var("CARGO_PKG_VERSION_MAJOR"), var("CARGO_PKG_VERSION_MINOR"), var("CARGO_PKG_VERSION_PATCH"));
    let versao = lib_versao(&var("CARGO_PKG_VERSION"));
    let rc = format!(
        r#"#pragma code_page(65001)
1 ICON "{ico}"
1 VERSIONINFO
FILEVERSION {ma},{mi},{pa},0
PRODUCTVERSION {ma},{mi},{pa},0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "Octávio Filipe Pereira Gonçalves CT7BFV"
      VALUE "FileDescription", "LogBeamLink"
      VALUE "FileVersion", "{versao}"
      VALUE "InternalName", "logbeamlink"
      VALUE "LegalCopyright", "© 2026 Octávio Filipe Pereira Gonçalves CT7BFV · GPL-3.0-or-later"
      VALUE "OriginalFilename", "logbeamlink.exe"
      VALUE "ProductName", "LogBeamLink"
      VALUE "ProductVersion", "{versao}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    let rc_ficheiro = saida.join("logbeamlink.rc");
    let objecto = saida.join("logbeamlink-recursos.o");
    std::fs::write(&rc_ficheiro, rc).expect("writing logbeamlink.rc");
    let windres = env::var("WINDRES").unwrap_or_else(|_| "windres".into());
    let estado = Command::new(&windres)
        .args(["--codepage=65001", "-O", "coff", "-i"])
        .arg(&rc_ficheiro)
        .arg("-o")
        .arg(&objecto)
        .status()
        .unwrap_or_else(|e| panic!("{windres}: {e}"));
    assert!(estado.success(), "{windres} failed");
    println!("cargo:rustc-link-arg-bins={}", objecto.display());
}

/// "1.0.0-rc12" is shown "1.0.0~rc12", as in the program (src/lib.rs).
fn lib_versao(cargo: &str) -> String {
    cargo.replace("-rc", "~rc")
}
