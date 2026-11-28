//! Histórico local do bench: um arquivo JSON na pasta de dados do app, com as
//! execuções mais recentes primeiro. Nada sai da máquina.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::BenchReport;
use crate::error::InspectreError;

/// Quantas execuções o histórico guarda. Ao passar disso, a mais antiga sai.
pub const MAX_ENTRIES: usize = 100;

const FILE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct BenchHistoryEntry {
    pub id: String,
    /// Data e hora em RFC 3339, UTC.
    pub recorded_at: String,
    pub app_version: String,
    pub cpu_name: String,
    pub duration_secs: u64,
    pub report: BenchReport,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HistoryFile {
    schema_version: u32,
    entries: Vec<BenchHistoryEntry>,
}

pub struct BenchHistoryStore {
    path: PathBuf,
}

impl BenchHistoryStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Lista as execuções, a mais recente primeiro. Arquivo ausente é
    /// histórico vazio. Arquivo ilegível é movido para `*.corrupt` e o
    /// histórico recomeça, em vez de travar o bench para sempre.
    pub fn list(&self) -> Result<Vec<BenchHistoryEntry>, InspectreError> {
        let raw = match std::fs::read(&self.path) {
            Ok(raw) => raw,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => return Err(err.into()),
        };
        match serde_json::from_slice::<HistoryFile>(&raw) {
            Ok(file) => Ok(file.entries),
            Err(err) => {
                let backup = corrupt_backup_path(&self.path);
                tracing::warn!(
                    ?err,
                    backup = %backup.display(),
                    "histórico do bench ilegível; movendo para backup"
                );
                std::fs::rename(&self.path, &backup)?;
                Ok(Vec::new())
            }
        }
    }

    /// Grava a execução no topo e descarta as que passarem de `MAX_ENTRIES`.
    pub fn append(&self, entry: BenchHistoryEntry) -> Result<(), InspectreError> {
        let mut entries = self.list()?;
        entries.insert(0, entry);
        entries.truncate(MAX_ENTRIES);
        self.write(entries)
    }

    /// Remove uma execução. Devolve `false` quando o id não existe.
    pub fn remove(&self, id: &str) -> Result<bool, InspectreError> {
        let mut entries = self.list()?;
        let before = entries.len();
        entries.retain(|entry| entry.id != id);
        if entries.len() == before {
            return Ok(false);
        }
        self.write(entries)?;
        Ok(true)
    }

    pub fn clear(&self) -> Result<(), InspectreError> {
        self.write(Vec::new())
    }

    /// Escreve num arquivo temporário e renomeia por cima, para uma queda no
    /// meio da gravação não deixar o histórico pela metade.
    fn write(&self, entries: Vec<BenchHistoryEntry>) -> Result<(), InspectreError> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let file = HistoryFile {
            schema_version: FILE_SCHEMA_VERSION,
            entries,
        };
        let json = serde_json::to_vec_pretty(&file)
            .map_err(|err| InspectreError::Internal(format!("histórico do bench: {err}")))?;
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

fn corrupt_backup_path(path: &Path) -> PathBuf {
    let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%S");
    path.with_extension(format!("corrupt-{stamp}.json"))
}

/// Id estável e ordenável a partir do instante da gravação.
pub fn new_entry_id(now: chrono::DateTime<chrono::Utc>) -> String {
    now.format("%Y%m%dT%H%M%S%3fZ").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probes::bench::{BenchResult, BenchScore, BENCH_VERSION};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let dir = std::env::temp_dir()
                .join(format!("inspectre-{label}-{}-{nanos}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn store(&self) -> BenchHistoryStore {
            BenchHistoryStore::new(self.0.join("bench-history.json"))
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn score(throughput: f64) -> BenchScore {
        BenchScore {
            throughput,
            iterations: 10,
            duration_ms: 1000,
            thread_count: 1,
        }
    }

    fn result(name: &str) -> BenchResult {
        BenchResult {
            name: name.to_string(),
            unit: "B/s".to_string(),
            single_thread: score(100.0),
            multi_thread: score(400.0),
            scaling: 4.0,
        }
    }

    fn entry(id: &str) -> BenchHistoryEntry {
        BenchHistoryEntry {
            id: id.to_string(),
            recorded_at: "2026-11-28T12:00:00Z".to_string(),
            app_version: "0.4.0".to_string(),
            cpu_name: "CPU de teste".to_string(),
            duration_secs: 3,
            report: BenchReport {
                bench_version: BENCH_VERSION,
                sha256: result("sha256"),
                aes256: result("aes256"),
                prime: result("prime"),
                total_duration_ms: 6000,
            },
        }
    }

    fn ids(entries: &[BenchHistoryEntry]) -> Vec<&str> {
        entries.iter().map(|e| e.id.as_str()).collect()
    }

    #[test]
    fn sem_arquivo_o_historico_e_vazio() {
        let dir = TempDir::new("vazio");
        assert!(dir.store().list().unwrap().is_empty());
    }

    #[test]
    fn grava_e_lista_a_mais_recente_primeiro() {
        let dir = TempDir::new("ordem");
        let store = dir.store();
        store.append(entry("a")).unwrap();
        store.append(entry("b")).unwrap();
        let listed = store.list().unwrap();
        assert_eq!(ids(&listed), vec!["b", "a"]);
        assert_eq!(listed[0].report.sha256.multi_thread.throughput, 400.0);
    }

    #[test]
    fn descarta_as_mais_antigas_acima_do_limite() {
        let dir = TempDir::new("limite");
        let store = dir.store();
        for i in 0..MAX_ENTRIES + 3 {
            store.append(entry(&format!("{i:03}"))).unwrap();
        }
        let listed = store.list().unwrap();
        assert_eq!(listed.len(), MAX_ENTRIES);
        assert_eq!(listed[0].id, format!("{:03}", MAX_ENTRIES + 2));
        assert_eq!(listed.last().unwrap().id, "003");
    }

    #[test]
    fn remove_so_a_execucao_pedida() {
        let dir = TempDir::new("remove");
        let store = dir.store();
        store.append(entry("a")).unwrap();
        store.append(entry("b")).unwrap();
        assert!(store.remove("a").unwrap());
        assert!(!store.remove("nao-existe").unwrap());
        assert_eq!(ids(&store.list().unwrap()), vec!["b"]);
    }

    #[test]
    fn limpa_o_historico() {
        let dir = TempDir::new("limpa");
        let store = dir.store();
        store.append(entry("a")).unwrap();
        store.clear().unwrap();
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn arquivo_corrompido_vira_backup_e_o_historico_recomeca() {
        let dir = TempDir::new("corrompido");
        let store = dir.store();
        std::fs::write(dir.0.join("bench-history.json"), b"{ isto nao e json").unwrap();

        assert!(store.list().unwrap().is_empty());
        let backups: Vec<_> = std::fs::read_dir(&dir.0)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().contains("corrupt"))
            .collect();
        assert_eq!(backups.len(), 1);

        store.append(entry("a")).unwrap();
        assert_eq!(ids(&store.list().unwrap()), vec!["a"]);
    }

    #[test]
    fn arquivo_gravado_tem_versao_de_esquema() {
        let dir = TempDir::new("esquema");
        let store = dir.store();
        store.append(entry("a")).unwrap();
        let raw = std::fs::read_to_string(dir.0.join("bench-history.json")).unwrap();
        let json: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(json["schemaVersion"], 1);
        assert_eq!(json["entries"][0]["report"]["benchVersion"], BENCH_VERSION);
    }

    #[test]
    fn id_e_ordenavel_pelo_instante() {
        use chrono::TimeZone;
        let earlier = chrono::Utc.with_ymd_and_hms(2026, 11, 28, 9, 5, 1).unwrap();
        let later = earlier + chrono::Duration::milliseconds(1);
        assert_eq!(new_entry_id(earlier), "20261128T090501000Z");
        assert!(new_entry_id(later) > new_entry_id(earlier));
    }
}
