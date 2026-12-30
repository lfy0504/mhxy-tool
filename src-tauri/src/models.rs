use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::game_data::{AUTO_SKILL_CAP, SKILL_SLOT_COUNT};
use crate::skills::SkillTier;

pub const DATA_VERSION: u32 = 2;
pub const AVATAR_DATA_URL_PREFIX: &str = "data:image/png;base64,";
/// Roughly 180 KB of PNG bytes; the cropped 115×115 portrait is far smaller.
pub const MAX_AVATAR_DATA_URL_LEN: usize = 240_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SkillLevel {
    pub slot: u8,
    pub level: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SkillTargetMode {
    Auto,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Character {
    pub id: String,
    pub name: String,
    /// True after the user edits the name by hand. Character screenshot OCR must then keep it.
    #[serde(default)]
    pub name_manually_edited: bool,
    pub sect: String,
    pub level: u32,
    /// Experience required to advance from the current level (the "升级经验" field).
    pub upgrade_exp: u64,
    /// Available experience shown in the "获得经验" field.
    pub current_exp: u64,
    /// 储备金, the only currency used to cover the reserve shortfall.
    pub reserve: u64,
    /// 存银, kept for reference and deliberately excluded from the reserve calculation.
    pub cash: u64,
    pub skills: Vec<SkillLevel>,
    pub target_level: u32,
    pub target_skill_mode: SkillTargetMode,
    /// Used when `target_skill_mode` is `Custom`, allowing post-ascension plans up to 180.
    pub custom_skill_target: u32,
    /// Optional per-skill targets in visual-slot order (slot 1 at index 0).
    /// Empty means every skill falls back to `target_skill_mode` / `custom_skill_target`.
    #[serde(default)]
    pub skill_targets: Vec<u32>,
    /// Character portrait cropped from the 道具行囊 screenshot as a PNG data URL.
    /// Empty means the UI falls back to the initial-letter avatar.
    #[serde(default)]
    pub avatar: String,
    pub created_at: u64,
    pub updated_at: u64,
}

impl Character {
    pub fn new(now: u64) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "新角色".into(),
            name_manually_edited: false,
            sect: "待识别".into(),
            level: 1,
            upgrade_exp: 110,
            current_exp: 0,
            reserve: 0,
            cash: 0,
            skills: (1..=SKILL_SLOT_COUNT as u8)
                .map(|slot| SkillLevel { slot, level: 0 })
                .collect(),
            target_level: 69,
            target_skill_mode: SkillTargetMode::Auto,
            custom_skill_target: AUTO_SKILL_CAP,
            skill_targets: Vec::new(),
            avatar: String::new(),
            created_at: now,
            updated_at: now,
        }
    }

    /// A transparent, editable example populated from the three screenshots supplied with the task.
    pub fn demo(now: u64) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "天天开心く".into(),
            name_manually_edited: false,
            sect: "凌波城".into(),
            level: 55,
            upgrade_exp: 844_972,
            current_exp: 9_794_377,
            reserve: 65_999,
            cash: 1_185_607,
            skills: [20, 30, 40, 65, 65, 40, 59]
                .into_iter()
                .enumerate()
                .map(|(index, level)| SkillLevel {
                    slot: index as u8 + 1,
                    level,
                })
                .collect(),
            target_level: 69,
            target_skill_mode: SkillTargetMode::Auto,
            custom_skill_target: AUTO_SKILL_CAP,
            skill_targets: Vec::new(),
            avatar: String::new(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn normalize(&mut self) {
        let now = now_millis();
        if self.id.trim().is_empty() {
            self.id = uuid::Uuid::new_v4().to_string();
        }
        self.name = self.name.trim().to_string();
        self.sect = self.sect.trim().to_string();
        self.level = self.level.clamp(1, crate::game_data::MAX_CHARACTER_LEVEL);
        self.target_level = self
            .target_level
            .clamp(1, crate::game_data::MAX_CHARACTER_LEVEL);
        self.custom_skill_target = self
            .custom_skill_target
            .min(crate::game_data::MAX_SKILL_LEVEL);
        if self.skill_targets.len() == SKILL_SLOT_COUNT {
            for target in &mut self.skill_targets {
                *target = (*target).min(crate::game_data::MAX_SKILL_LEVEL);
            }
        } else {
            self.skill_targets.clear();
        }
        self.skills.sort_by_key(|skill| skill.slot);
        self.skills
            .retain(|skill| (1..=SKILL_SLOT_COUNT as u8).contains(&skill.slot));
        for slot in 1..=SKILL_SLOT_COUNT as u8 {
            if let Some(skill) = self.skills.iter_mut().find(|skill| skill.slot == slot) {
                skill.level = skill.level.min(crate::game_data::MAX_SKILL_LEVEL);
            } else {
                self.skills.push(SkillLevel { slot, level: 0 });
            }
        }
        self.skills.sort_by_key(|skill| skill.slot);
        let avatar_ok = self.avatar.starts_with(AVATAR_DATA_URL_PREFIX)
            && self.avatar.len() <= MAX_AVATAR_DATA_URL_LEN;
        if !avatar_ok {
            self.avatar.clear();
        }
        if self.created_at == 0 {
            self.created_at = now;
        }
        self.updated_at = now;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppData {
    pub version: u32,
    pub selected_id: Option<String>,
    pub characters: Vec<Character>,
    /// Reserved for the item-management module.
    #[serde(default)]
    pub items: Vec<serde_json::Value>,
    /// Reserved for the daily-earnings module.
    #[serde(default)]
    pub earnings: Vec<serde_json::Value>,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            version: DATA_VERSION,
            selected_id: None,
            characters: Vec::new(),
            items: Vec::new(),
            earnings: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SkillPlan {
    pub slot: u8,
    /// Skill name from the sect profile (fallback: "技能 N").
    pub name: String,
    /// Frontend asset key for the real in-game skill icon; `None` for unknown sects.
    pub icon_key: Option<String>,
    /// 1 = upgrade first. The main skill is always priority 1 for a known sect profile.
    pub priority: u8,
    pub is_main: bool,
    /// Daily-value grouping shown as the 主要 / 次要 / 不必要 tag.
    pub tier: SkillTier,
    /// Short role label such as 核心输出 / 命中 / 防御.
    pub focus: String,
    /// One-line explanation from the guide/profile.
    pub effect: String,
    pub current_level: u32,
    /// The target chosen for this skill before the main-skill cap is applied.
    pub requested_target: u32,
    pub effective_target: u32,
    pub levels_gained: u32,
    pub exp_needed: u64,
    pub reserve_needed: u64,
}

/// The character-level gate inside the 30–120 window: at least five sect skills
/// must reach a required level before the character can cross the next level-up.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SkillGate {
    /// Highest level whose arrival is covered by this gate (capped at 121).
    pub through_level: u32,
    pub required_level: u32,
    pub required_count: u32,
    pub qualified_count: u32,
    pub met: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpgradePlan {
    pub target_level: u32,
    pub current_level: u32,
    pub skill_target: u32,
    pub skill_target_auto: bool,
    /// Final target of the main skill. It is raised to at least the highest current
    /// non-main skill, because other skills may never be higher than the main skill.
    pub main_skill_target: Option<u32>,
    pub skill_gate: Option<SkillGate>,
    pub character_exp_needed: u64,
    pub skill_exp_needed: u64,
    pub total_exp_needed: u64,
    pub exp_owned: u64,
    pub exp_shortfall: u64,
    pub exp_surplus: u64,
    pub skill_reserve_needed: u64,
    pub reserve_owned: u64,
    pub reserve_shortfall: u64,
    pub reserve_surplus: u64,
    pub skills: Vec<SkillPlan>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CharacterRecognition {
    pub name: String,
    pub sect: String,
    pub level: u32,
    pub upgrade_exp: u64,
    pub current_exp: u64,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SkillRecognition {
    pub levels: Vec<SkillLevel>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BagRecognition {
    pub reserve: u64,
    pub cash: u64,
    /// The character portrait from the bag window as a PNG data URL, when cropped.
    #[serde(default)]
    pub avatar: Option<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OcrRecognition {
    Character(CharacterRecognition),
    Skills(SkillRecognition),
    Bag(BagRecognition),
}

pub fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or_default()
}
