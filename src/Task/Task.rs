use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Task{
    pub title: String,
    // #[serde(default = "default_completed")]
    #[serde(default)]
    pub completed: bool,
    pub note : Option<String>,

    #[serde(default = "current_date")]
    pub date: String
}

pub fn current_date() -> String{
    Utc::now().to_rfc3339()
}
fn default_completed() -> Option<bool> {
    Some(false)
}