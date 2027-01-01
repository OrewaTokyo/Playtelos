use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct G { pub id: u64, pub name: String, pub mins: u64, pub recent: u64 }

pub fn hours(m: u64) -> String { format!("{:.1} h", m as f64 / 60.0) }
