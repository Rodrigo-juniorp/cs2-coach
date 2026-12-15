//! Persistência local em JSON.
//!
//! Estratégia:
//! - um único arquivo `data.json` no diretório de dados do usuário;
//! - escrita atômica (arquivo temporário + rename) para nunca corromper o save
//!   no meio de uma gravação;
//! - arquivo corrompido é preservado como backup antes de recomeçar do zero;
//! - migração por `schema_version`.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::model::{Store, SCHEMA_VERSION};

/// Diretório de dados. Pode ser sobrescrito por `CS2_COACH_DIR` (usado em testes).
pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("CS2_COACH_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("cs2-coach");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".cs2-coach");
    }
    PathBuf::from(".cs2-coach")
}

pub fn data_path() -> PathBuf {
    data_dir().join("data.json")
}

/// Resultado da carga: o estado e um aviso opcional para mostrar na interface.
pub struct LoadResult {
    pub store: Store,
    pub warning: Option<String>,
}

/// Carrega o estado do disco. Nunca falha: em caso de erro devolve um estado
/// novo e um aviso legível.
pub fn load() -> LoadResult {
    load_from(&data_path())
}

pub fn load_from(path: &Path) -> LoadResult {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) => {
            if err.kind() == std::io::ErrorKind::NotFound {
                return LoadResult {
                    store: Store::default(),
                    warning: None,
                };
            }
            return LoadResult {
                store: Store::default(),
                warning: Some(format!("Não consegui ler o save: {err}")),
            };
        }
    };

    // Editores como o Bloco de Notas salvam UTF-8 com BOM, e o serde_json não
    // aceita o BOM. Remover aqui evita "save inválido" em arquivo editado à mão.
    let text = text.trim_start_matches('\u{feff}');

    match serde_json::from_str::<Store>(text) {
        Ok(mut store) => {
            migrate(&mut store);
            LoadResult {
                store,
                warning: None,
            }
        }
        Err(err) => {
            let backup = backup_corrupted(path);
            LoadResult {
                store: Store::default(),
                warning: Some(match backup {
                    Some(name) => format!(
                        "Save inválido ({err}). Guardei uma cópia em {name} e comecei um novo."
                    ),
                    None => format!("Save inválido ({err}). Comecei um estado novo."),
                }),
            }
        }
    }
}

/// Aplica migrações de formato. Hoje só valida a versão; novas migrações entram
/// aqui conforme o formato evoluir.
pub fn migrate(store: &mut Store) {
    if store.schema_version < SCHEMA_VERSION {
        store.schema_version = SCHEMA_VERSION;
    }
    if store.next_id == 0 {
        store.next_id = store.sessions.iter().map(|s| s.id).max().unwrap_or(0) + 1;
    }
}

/// Salva de forma atômica. Erros voltam como texto pronto para a interface.
pub fn save(store: &Store) -> Result<(), String> {
    save_to(&data_path(), store)
}

pub fn save_to(path: &Path, store: &Store) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("Falha ao criar {dir:?}: {e}"))?;
    }

    let json = serde_json::to_string_pretty(store)
        .map_err(|e| format!("Falha ao serializar o save: {e}"))?;

    let tmp = path.with_extension("json.tmp");
    {
        let mut file =
            fs::File::create(&tmp).map_err(|e| format!("Falha ao criar arquivo temporário: {e}"))?;
        file.write_all(json.as_bytes())
            .map_err(|e| format!("Falha ao escrever o save: {e}"))?;
        file.sync_all()
            .map_err(|e| format!("Falha ao sincronizar o save: {e}"))?;
    }

    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Falha ao substituir o save: {e}")
    })
}

/// Guarda uma cópia do arquivo inválido e devolve o nome gerado.
fn backup_corrupted(path: &Path) -> Option<String> {
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let backup = path.with_file_name(format!("data.corrupt-{stamp}.json"));
    fs::copy(path, &backup).ok()?;
    Some(
        backup
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Session, SessionKind};
    use chrono::NaiveDate;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cs2-coach-test-{name}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn salva_e_carrega_sem_perder_dados() {
        let dir = temp_dir("roundtrip");
        let path = dir.join("data.json");
        let mut store = Store::default();
        store.profile.nickname = "juior".into();
        store.insert_session(Session::new(
            0,
            NaiveDate::from_ymd_opt(2026, 3, 4).unwrap(),
            SessionKind::Match,
        ));

        save_to(&path, &store).unwrap();
        let loaded = load_from(&path);
        assert!(loaded.warning.is_none());
        assert_eq!(loaded.store.profile.nickname, "juior");
        assert_eq!(loaded.store.sessions.len(), 1);
    }

    #[test]
    fn arquivo_corrompido_gera_backup_e_estado_novo() {
        let dir = temp_dir("corrupt");
        let path = dir.join("data.json");
        fs::write(&path, "{ isso nao e json").unwrap();

        let loaded = load_from(&path);
        assert!(loaded.warning.is_some());
        assert!(loaded.store.sessions.is_empty());
        let backups = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains("corrupt"))
            .count();
        assert_eq!(backups, 1);
    }

    #[test]
    fn salvar_cria_diretorio_ausente() {
        let dir = temp_dir("mkdir");
        let path = dir.join("sub").join("data.json");
        save_to(&path, &Store::default()).unwrap();
        assert!(path.exists());
    }

    #[test]
    fn aceita_arquivo_com_bom_utf8() {
        // Bloco de Notas e PowerShell (5.1) gravam UTF-8 com BOM.
        let dir = temp_dir("bom");
        let path = dir.join("data.json");
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(br#"{ "schema_version": 1, "profile": { "nickname": "bom" } }"#);
        fs::write(&path, bytes).unwrap();

        let loaded = load_from(&path);
        assert!(loaded.warning.is_none(), "BOM não deveria invalidar o save");
        assert_eq!(loaded.store.profile.nickname, "bom");
    }
}
