pub mod dump;

use anyhow::Context as _;
use sqlx::SqlitePool;
use std::path::PathBuf;

pub struct Ctx {
    pub db: SqlitePool,
    pub dir: PathBuf,
}

impl Ctx {
    pub async fn load() -> anyhow::Result<Self> {
        let dir = dirs::data_dir()
            .context("dossier de données introuvable")?
            .join("YokaiOdyssey");
        std::fs::create_dir_all(&dir)?;

        let path = dir.join("odyssey.db").display().to_string().replace('\\', "/");
        let db = SqlitePool::connect(&format!("sqlite://{path}?mode=rwc")).await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS installs (
                id INTEGER PRIMARY KEY,
                title_id INTEGER NOT NULL,
                dump_path TEXT NOT NULL,
                fingerprint TEXT NOT NULL,
                created_at INTEGER NOT NULL DEFAULT (unixepoch()))",
        )
        .execute(&db)
        .await?;

        Ok(Self { db, dir })
    }

    pub async fn register_install(
        &self,
        info: &dump::DumpInfo,
        path: &std::path::Path,
    ) -> anyhow::Result<i64> {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO installs (title_id, dump_path, fingerprint) VALUES (?1, ?2, ?3) RETURNING id",
        )
        .bind(info.title_id as i64)
        .bind(path.display().to_string())
        .bind(&info.fingerprint)
        .fetch_one(&self.db)
        .await?;
        Ok(id)
    }

    pub async fn launch(&self, id: i64, token: Option<&str>) -> anyhow::Result<()> {
        let dump: Option<String> = sqlx::query_scalar("SELECT dump_path FROM installs WHERE id = ?1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        anyhow::ensure!(dump.is_some(), "ajoute d'abord un dump avec le bouton en bas à droite");

        let exe = self.dir.join("engine").join("yw2.exe");
        anyhow::ensure!(exe.exists(), "le module de jeu n'est pas encore compilé");

        let mut cmd = tokio::process::Command::new(exe);
        if let Some(t) = token {
            cmd.env("YWM_SESSION", t);
        }
        cmd.spawn()?;
        Ok(())
    }
}