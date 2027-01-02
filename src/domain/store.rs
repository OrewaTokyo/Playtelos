use super::game::G;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Store { pub id: String, pub key: String, pub games: Vec<G>, pub log: BTreeMap<String, u64>, #[serde(default)] pub block_screenshots: bool, #[serde(default)] pub plays: BTreeMap<String, BTreeMap<u64, u64>> }
