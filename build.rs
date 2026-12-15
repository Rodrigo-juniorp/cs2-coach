//! Recursos do executável no Windows: grava o ícone dentro do `.exe`.
//!
//! O menu Iniciar, o Explorer e "fixar na barra de tarefas" mostram o ícone
//! **embutido no executável** — apontar o ícone no atalho não basta para a busca
//! do Iniciar, que resolve o `.exe` de destino. Sem este recurso o app aparece
//! com o ícone genérico de aplicativo.
//!
//! O `.ico` é gerado por `tools/make-icon.ps1` (o mesmo desenho que `src/icon.rs`
//! pinta na janela) e fica versionado em `assets/icon.ico`.
//!
//! O script de recursos é montado em `OUT_DIR` com o ícone copiado para lá: o
//! compilador de recursos (`rc.exe` ou `windres`) não entende `\` como separador
//! dentro do `.rc` e tropeça em caminhos com espaço ou acento — que é justamente
//! o caso desta pasta de projeto.
//!
//! Se a ferramenta não existir, o build continua com um aviso: um build sem
//! ícone é melhor que um build quebrado.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    match aplicar_icone() {
        Ok(()) => {}
        Err(motivo) => println!("cargo:warning=icone do executavel nao aplicado: {motivo}"),
    }
}

fn aplicar_icone() -> Result<(), String> {
    let out = PathBuf::from(std::env::var("OUT_DIR").map_err(|e| e.to_string())?);
    std::fs::copy("assets/icon.ico", out.join("app.ico"))
        .map_err(|e| format!("copiar assets/icon.ico: {e}"))?;

    // Caminho relativo e compiler rodando com current_dir = OUT_DIR: o caminho
    // real do projeto nunca aparece dentro do .rc.
    std::fs::write(out.join("app.rc"), "1 ICON \"app.ico\"\n")
        .map_err(|e| format!("escrever app.rc: {e}"))?;

    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let (ferramenta, recurso, args) = if env == "msvc" {
        let rc = achar_rc().ok_or("rc.exe nao encontrado (instale o Windows SDK)")?;
        let args = vec![
            "/nologo".to_string(),
            "/fo".to_string(),
            "app.res".to_string(),
            "app.rc".to_string(),
        ];
        (rc, "app.res", args)
    } else {
        let windres =
            achar_no_path("windres.exe").ok_or("windres nao encontrado (WinLibs ou MSYS2)")?;
        let args = vec![
            "-i".to_string(),
            "app.rc".to_string(),
            "-o".to_string(),
            "app.o".to_string(),
            "-O".to_string(),
            "coff".to_string(),
        ];
        (windres, "app.o", args)
    };

    let saida = Command::new(&ferramenta)
        .current_dir(&out)
        .args(&args)
        .output()
        .map_err(|e| format!("executar {}: {e}", ferramenta.display()))?;

    if !saida.status.success() {
        let erro = String::from_utf8_lossy(&saida.stderr);
        let erro = erro.trim();
        return Err(format!(
            "{} falhou ({}): {erro}",
            ferramenta.display(),
            saida.status
        ));
    }

    println!("cargo:rustc-link-arg-bins={}", out.join(recurso).display());
    Ok(())
}

fn achar_no_path(nome: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(nome))
        .find(|candidato| candidato.is_file())
}

/// `rc.exe` do Windows SDK, que não costuma estar no PATH.
fn achar_rc() -> Option<PathBuf> {
    if let Some(no_path) = achar_no_path("rc.exe") {
        return Some(no_path);
    }
    let kits = std::env::var_os("ProgramFiles(x86)").or_else(|| std::env::var_os("ProgramFiles"))?;
    let bin = Path::new(&kits).join("Windows Kits").join("10").join("bin");
    let mut versoes: Vec<PathBuf> = std::fs::read_dir(bin)
        .ok()?
        .filter_map(|entrada| Some(entrada.ok()?.path()))
        .filter(|caminho| caminho.is_dir())
        .collect();
    versoes.sort();
    versoes.reverse();
    versoes
        .into_iter()
        .map(|versao| versao.join("x64").join("rc.exe"))
        .find(|candidato| candidato.is_file())
}
