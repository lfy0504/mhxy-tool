//! Sect-skill names, icon keys, guide priority and the main-skill cap.
//!
//! The level capsules in the supplied skill screenshot are read in visual order:
//!   1 left-top      2 top-center    3 right-top
//!   4 left-middle   5 center-middle 6 right-middle
//!                   7 center-bottom
//!
//! For 凌波城 the icons were matched against the archived 17173 skill tooltips and the
//! names/effects against the official skill table. Priority is a daily-PvE/value ranking:
//! main skill first, then the three core stat/output skills, then the lower-frequency
//! defence, utility and survival skills.

use crate::game_data::SKILL_SLOT_COUNT;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillDefinition {
    /// Position used by OCR (visual reading order), not the guide priority.
    pub slot: u8,
    pub name: String,
    pub icon_key: Option<&'static str>,
    /// 1 = upgrade first. The main skill is always 1.
    pub priority: u8,
    pub is_main: bool,
    pub focus: &'static str,
    pub effect: &'static str,
}

struct LingboMeta {
    slot: u8,
    name: &'static str,
    icon_key: &'static str,
    priority: u8,
    is_main: bool,
    focus: &'static str,
    effect: &'static str,
}

/// 凌波城 "日常成长 / 性价比" reference order.
/// Source summary:
/// - official skill table: https://xyq.163.com/mp013.html
/// - main-skill cap and guide discussion: 17173 / NGA (linked in README)
const LINGBO_META: [LingboMeta; SKILL_SLOT_COUNT] = [
    LingboMeta {
        slot: 1,
        name: "武神显圣",
        icon_key: "wushen-xiansheng",
        priority: 6,
        is_main: false,
        focus: "辅助",
        effect: "碎星诀增伤、镇魂诀抗封；日常按需提升，优先级靠后",
    },
    LingboMeta {
        slot: 2,
        name: "九转玄功",
        icon_key: "jiuzhuan-xuangong",
        priority: 7,
        is_main: false,
        focus: "生存",
        effect: "不动如山减伤；偏生存与 PK，日常最后再补",
    },
    LingboMeta {
        slot: 3,
        name: "啸傲",
        icon_key: "xiaoao",
        priority: 5,
        is_main: false,
        focus: "灵力",
        effect: "提高灵力；穿云破空可制作临时符，按需提升",
    },
    LingboMeta {
        slot: 4,
        name: "气吞山河",
        icon_key: "qitun-shanhe",
        priority: 2,
        is_main: false,
        focus: "核心输出",
        effect: "按等级提高伤害；含浪涌、翻江搅海等主攻法术",
    },
    LingboMeta {
        slot: 5,
        name: "天地无极",
        icon_key: "tiandi-wuji",
        priority: 1,
        is_main: true,
        focus: "主技能",
        effect: "主技能｜其他技能等级不能高于它；提高战意带来的伤害",
    },
    LingboMeta {
        slot: 6,
        name: "诛魔",
        icon_key: "zhumo",
        priority: 4,
        is_main: false,
        focus: "防御",
        effect: "按等级提高防御；含腾雷、指地成钢",
    },
    LingboMeta {
        slot: 7,
        name: "法天象地",
        icon_key: "fatian-xiangdi",
        priority: 3,
        is_main: false,
        focus: "命中",
        effect: "按等级提高命中；含无穷妙道、纵地金光",
    },
];

/// Definitions ordered by guide priority (the first entry is the main skill for 凌波城).
pub fn definitions_for_sect(sect: &str) -> Vec<SkillDefinition> {
    if sect.contains("凌波") {
        let mut definitions: Vec<SkillDefinition> = LINGBO_META
            .iter()
            .map(|meta| SkillDefinition {
                slot: meta.slot,
                name: meta.name.to_string(),
                icon_key: Some(meta.icon_key),
                priority: meta.priority,
                is_main: meta.is_main,
                focus: meta.focus,
                effect: meta.effect,
            })
            .collect();
        definitions.sort_by_key(|definition| definition.priority);
        definitions
    } else {
        // Other sects can still be tracked by the 7 visual slots. Their names/icons/guides
        // are not guessed; the UI shows neutral slot labels until a sect profile is added.
        (1..=SKILL_SLOT_COUNT as u8)
            .map(|slot| SkillDefinition {
                slot,
                name: format!("技能 {slot}"),
                icon_key: None,
                priority: slot,
                is_main: false,
                focus: "通用",
                effect: "该门派的图标、名称和攻略顺序尚未内置，暂按截图读序显示",
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lingbo_is_ordered_by_daily_growth_priority() {
        let definitions = definitions_for_sect("凌波城");
        let names: Vec<&str> = definitions
            .iter()
            .map(|definition| definition.name.as_str())
            .collect();
        assert_eq!(
            names,
            vec![
                "天地无极",
                "气吞山河",
                "法天象地",
                "诛魔",
                "啸傲",
                "武神显圣",
                "九转玄功",
            ]
        );
        let priorities: Vec<u8> = definitions
            .iter()
            .map(|definition| definition.priority)
            .collect();
        assert_eq!(priorities, vec![1, 2, 3, 4, 5, 6, 7]);
        assert!(definitions[0].is_main);
        assert!(definitions
            .iter()
            .skip(1)
            .all(|definition| !definition.is_main));
        assert_eq!(definitions[0].slot, 5);
        assert_eq!(definitions[0].icon_key, Some("tiandi-wuji"));
    }

    #[test]
    fn every_lingbo_slot_has_one_icon_and_a_unique_priority() {
        let definitions = definitions_for_sect("凌波城");
        assert_eq!(definitions.len(), SKILL_SLOT_COUNT);
        let mut slots: Vec<u8> = definitions
            .iter()
            .map(|definition| definition.slot)
            .collect();
        slots.sort_unstable();
        assert_eq!(slots, vec![1, 2, 3, 4, 5, 6, 7]);
        assert!(definitions
            .iter()
            .all(|definition| definition.icon_key.is_some()));
    }

    #[test]
    fn unknown_sects_fall_back_to_neutral_slots_without_main_cap() {
        let definitions = definitions_for_sect("龙宫");
        assert_eq!(definitions.len(), 7);
        assert_eq!(definitions[0].name, "技能 1");
        assert!(definitions.iter().all(|definition| !definition.is_main));
        assert!(definitions
            .iter()
            .all(|definition| definition.icon_key.is_none()));
    }
}
