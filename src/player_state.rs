use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

const STALE_SECS: u64 = 5;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct PlayerState {
    pub title: String,
    pub status: String,
    pub elapsed_secs: u32,
    pub updated_unix: u64,
}

pub fn path() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into()))
        .join(".cache/aurore/player.json")
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn write(state: &PlayerState) {
    let p = path();
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(body) = serde_json::to_string(state) {
        let tmp = p.with_extension("json.tmp");
        if fs::write(&tmp, body).is_ok() {
            let _ = fs::rename(&tmp, &p);
        }
    }
}

pub fn read_fresh() -> Option<PlayerState> {
    let text = fs::read_to_string(path()).ok()?;
    let state: PlayerState = serde_json::from_str(&text).ok()?;
    if now_unix().saturating_sub(state.updated_unix) > STALE_SECS {
        return None;
    }
    Some(state)
}
