use anyhow::{Context, Result, ensure};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::Write,
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::PathBuf,
};
use uuid::Uuid;

#[derive(Clone, Serialize, Deserialize)]
pub struct Alarm {
    pub due: DateTime<Utc>,
    pub ten: bool,
    pub agent: bool,
    pub id: String,
    #[serde(default)]
    pub mix: crate::audio::Mix,
}
impl Alarm {
    pub fn new(due: DateTime<Utc>, ten: bool, agent: bool, mix: crate::audio::Mix) -> Self {
        Self {
            due,
            ten,
            agent,
            mix,
            id: Uuid::new_v4().to_string(),
        }
    }
}
pub struct Store {
    dir: PathBuf,
    lock: File,
}
impl Store {
    pub fn open() -> Result<Self> {
        let dir = dirs::state_dir()
            .or_else(dirs::data_local_dir)
            .context("no state directory")?
            .join("wtfu");
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)?;
        let stat = dir.symlink_metadata()?;
        ensure!(
            stat.is_dir()
                && stat.uid() == rustix::process::geteuid().as_raw()
                && stat.mode() & 0o077 == 0,
            "need a private directory at {}",
            dir.display()
        );
        let lock = File::options()
            .create(true)
            .append(true)
            .open(dir.join("lock"))?;
        Ok(Self { dir, lock })
    }
    pub fn claim(&self) -> Result<()> {
        for _ in 0..5 {
            match self.lock.try_lock() {
                Ok(()) => return Ok(()),
                Err(std::fs::TryLockError::WouldBlock) => {
                    std::thread::sleep(std::time::Duration::from_millis(10))
                }
                Err(e) => return Err(e.into()),
            }
        }
        self.lock.try_lock().context("another alarm is running")
    }
    pub fn read(&self) -> Result<Vec<Alarm>> {
        let p = self.dir.join("alarm.json");
        if !p.try_exists()? {
            return Ok(vec![]);
        }
        let alarms: Vec<Alarm> = serde_json::from_reader(File::open(p)?)?;
        ensure!(alarms.len() <= 20, "too many alarms");
        for a in &alarms {
            Uuid::parse_str(&a.id)?;
            a.mix.validate()?;
            ensure!(
                a.mix.files == alarms[0].mix.files,
                "inconsistent track list"
            );
            ensure!(
                a.due.signed_duration_since(Utc::now()) < chrono::TimeDelta::hours(999),
                "invalid alarm deadline"
            );
        }
        Ok(alarms)
    }
    pub fn save(&self, a: &[Alarm]) -> Result<()> {
        let mut f = tempfile::NamedTempFile::new_in(&self.dir)?;
        serde_json::to_writer(&mut f, a)?;
        f.flush()?;
        f.as_file().sync_all()?;
        f.persist(self.dir.join("alarm.json"))?;
        File::open(&self.dir)?.sync_all()?;
        Ok(())
    }
    fn marker(&self, a: &Alarm) -> PathBuf {
        self.dir.join(format!("stop-{}", a.id))
    }
    pub fn stopped(&self, a: &Alarm) -> bool {
        self.marker(a).exists()
    }
    pub fn clean(&self, a: &Alarm) {
        let _ = fs::remove_file(self.marker(a));
    }
    pub fn control(&self, stop: bool, agent: bool, index: Option<usize>) -> Result<String> {
        let running = match self.lock.try_lock() {
            Ok(()) => false,
            Err(std::fs::TryLockError::WouldBlock) => true,
            Err(e) => return Err(e.into()),
        };
        let mut alarms = self.read()?;
        let mut ids = Vec::new();
        let mut lines = Vec::new();
        for (i, a) in alarms.iter().enumerate() {
            if index.is_some_and(|n| n != i + 1) {
                continue;
            }
            let left = (a.due - Utc::now()).num_milliseconds();
            let limit = i64::from(a.mix.seconds) * 1000;
            let ringing = running && left <= 0 && left > -limit;
            if agent && (!a.agent || !ringing || self.stopped(a)) {
                continue;
            }
            if stop {
                if running {
                    File::options()
                        .append(true)
                        .create(true)
                        .open(self.marker(a))?;
                }
                ids.push(a.id.clone());
            } else {
                let phase = if self.stopped(a) {
                    "stopping"
                } else if left <= -limit {
                    "expired"
                } else if !running {
                    "interrupted (wtfu resume)"
                } else if ringing {
                    "ringing"
                } else {
                    "armed"
                };
                lines.push(format!(
                    "{}  {}  {}  agent={}",
                    i + 1,
                    phase,
                    a.due.with_timezone(&chrono::Local).format("%F %R %:z"),
                    a.agent
                ));
            }
        }
        if stop {
            ensure!(!ids.is_empty(), "no matching alarm");
            if !running {
                alarms.retain(|a| !ids.contains(&a.id));
                self.save(&alarms)?;
            }
            return Ok(format!("stop requested for {}", ids.len()));
        }
        Ok(if lines.is_empty() {
            "idle".into()
        } else {
            lines.join("\n")
        })
    }
}
