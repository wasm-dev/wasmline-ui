use sqlx::{Row, SqlitePool};

pub struct JobStats {
    pub total: i64,
    pub succeeded: i64,
    pub failed: i64,
    pub active: i64,
}

pub struct ArtifactStats {
    pub total: i64,
    pub bytes: i64,
}

pub struct Stats {
    pub jobs: JobStats,
    pub artifacts: ArtifactStats,
    pub packages: i64,
}

pub async fn snapshot(pool: &SqlitePool) -> Result<Stats, sqlx::Error> {
    let jobs = sqlx::query(
        "SELECT COUNT(*) AS total, COALESCE(SUM(CASE WHEN status = 'succeeded' THEN 1 ELSE 0 END), 0) AS succeeded, COALESCE(SUM(CASE WHEN status = 'failed' THEN 1 ELSE 0 END), 0) AS failed, COALESCE(SUM(CASE WHEN status IN ('queued','running') THEN 1 ELSE 0 END), 0) AS active FROM jobs",
    ).fetch_one(pool).await?;
    let artifacts = sqlx::query("SELECT COUNT(*) AS total, COALESCE(SUM(size_bytes), 0) AS bytes FROM artifacts")
        .fetch_one(pool).await?;
    let packages = sqlx::query("SELECT COUNT(*) AS total FROM packages").fetch_one(pool).await?.get("total");
    Ok(Stats {
        jobs: JobStats { total: jobs.get("total"), succeeded: jobs.get("succeeded"), failed: jobs.get("failed"), active: jobs.get("active") },
        artifacts: ArtifactStats { total: artifacts.get("total"), bytes: artifacts.get("bytes") },
        packages,
    })
}
