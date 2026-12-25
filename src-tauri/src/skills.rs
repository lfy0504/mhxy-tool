//! Sect-skill names, icon keys, guide priority and the main-skill cap.
//!
//! The level capsules in the supplied skill screenshots are read in visual order:
//!   1 left-top      2 top-center    3 right-top
//!   4 left-middle   5 center-middle 6 right-middle
//!                   7 center-bottom
//!
//! For the five supported sects the icons were matched against archived 17173 / 九游
//! icon-reference strips and the names/effects against the official skill tables.
//! Priority is a daily-PvE/value ranking: main skill first, then the core output,
//! seal/utility or healing skills, then lower-frequency defence and convenience skills.

use crate::game_data::SKILL_SLOT_COUNT;
use serde::{Deserialize, Serialize};

/// How strongly the daily-value guide recommends investing in a skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SkillTier {
    Primary,
    Secondary,
    Unnecessary,
    Unknown,
}

impl SkillTier {
    #[cfg(test)]
    pub fn label(self) -> &'static str {
        match self {
            SkillTier::Primary => "主要",
            SkillTier::Secondary => "次要",
            SkillTier::Unnecessary => "不必要",
            SkillTier::Unknown => "通用",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillDefinition {
    /// Position used by OCR (visual reading order), not the guide priority.
    pub slot: u8,
    pub name: String,
    pub icon_key: Option<&'static str>,
    /// 1 = upgrade first. The main skill is always 1.
    pub priority: u8,
    pub is_main: bool,
    pub tier: SkillTier,
    pub focus: &'static str,
    pub effect: &'static str,
}

struct SkillMeta {
    slot: u8,
    name: &'static str,
    icon_key: &'static str,
    priority: u8,
    is_main: bool,
    focus: &'static str,
    effect: &'static str,
}

struct SectProfile {
    /// Short, stable token that also matches the names shown by the game / manual editing.
    match_key: &'static str,
    /// Guide priority 1..=primary_through is labelled 主要.
    primary_through: u8,
    /// Guide priority 1..=secondary_through is labelled 次要; later rows are 不必要.
    secondary_through: u8,
    skills: &'static [SkillMeta; SKILL_SLOT_COUNT],
}

impl SectProfile {
    fn tier_for(&self, priority: u8) -> SkillTier {
        if priority <= self.primary_through {
            SkillTier::Primary
        } else if priority <= self.secondary_through {
            SkillTier::Secondary
        } else {
            SkillTier::Unnecessary
        }
    }
}

/// 凌波城 "日常成长 / 性价比" reference order.
/// Source summary:
/// - official skill table: https://xyq.163.com/mp013.html
/// - main-skill cap and guide discussion: 17173 / NGA (linked in README)
const LINGBO_SKILLS: [SkillMeta; SKILL_SLOT_COUNT] = [
    SkillMeta {
        slot: 1,
        name: "武神显圣",
        icon_key: "wushen-xiansheng",
        priority: 6,
        is_main: false,
        focus: "辅助",
        effect: "碎星诀增伤、镇魂诀抗封；日常按需提升，优先级靠后",
    },
    SkillMeta {
        slot: 2,
        name: "九转玄功",
        icon_key: "jiuzhuan-xuangong",
        priority: 7,
        is_main: false,
        focus: "生存",
        effect: "不动如山减伤；偏生存与 PK，日常最后再补",
    },
    SkillMeta {
        slot: 3,
        name: "啸傲",
        icon_key: "xiaoao",
        priority: 5,
        is_main: false,
        focus: "灵力",
        effect: "提高灵力；穿云破空可制作临时符，按需提升",
    },
    SkillMeta {
        slot: 4,
        name: "气吞山河",
        icon_key: "qitun-shanhe",
        priority: 2,
        is_main: false,
        focus: "核心输出",
        effect: "按等级提高伤害；含浪涌、翻江搅海等主攻法术",
    },
    SkillMeta {
        slot: 5,
        name: "天地无极",
        icon_key: "tiandi-wuji",
        priority: 1,
        is_main: true,
        focus: "主技能",
        effect: "主技能｜其他技能等级不能高于它；提高战意带来的伤害",
    },
    SkillMeta {
        slot: 6,
        name: "诛魔",
        icon_key: "zhumo",
        priority: 4,
        is_main: false,
        focus: "防御",
        effect: "按等级提高防御；含腾雷、指地成钢",
    },
    SkillMeta {
        slot: 7,
        name: "法天象地",
        icon_key: "fatian-xiangdi",
        priority: 3,
        is_main: false,
        focus: "命中",
        effect: "按等级提高命中；含无穷妙道、纵地金光",
    },
];

/// 女儿村：日常固伤 / 封系性价比顺序。
/// 官方主技能是毒经；沉鱼落雁（雨落寒沙）是日常群秒核心，闭月羞花是封印核心。
const NVER_SKILLS: [SkillMeta; SKILL_SLOT_COUNT] = [
    SkillMeta {
        slot: 1,
        name: "沉鱼落雁",
        icon_key: "chen-yu-luo-yan",
        priority: 2,
        is_main: false,
        focus: "固伤核心",
        effect: "含满天花雨、情天恨海、雨落寒沙；日常固伤与群秒核心",
    },
    SkillMeta {
        slot: 2,
        name: "倾国倾城",
        icon_key: "qing-guo-qing-cheng",
        priority: 7,
        is_main: false,
        focus: "封印控制",
        effect: "含红袖添香、楚楚可怜、一笑倾城；日常只补升级门槛",
    },
    SkillMeta {
        slot: 3,
        name: "闭月羞花",
        icon_key: "bi-yue-xiu-hua",
        priority: 3,
        is_main: false,
        focus: "核心封印",
        effect: "含莲步轻舞、如花解语、似玉生香、娉婷嬝娜；核心封印",
    },
    SkillMeta {
        slot: 4,
        name: "香飘兰麝",
        icon_key: "xiang-piao-lan-she",
        priority: 5,
        is_main: false,
        focus: "灵力",
        effect: "按等级提高灵力；含轻如鸿毛",
    },
    SkillMeta {
        slot: 5,
        name: "毒经",
        icon_key: "du-jing",
        priority: 1,
        is_main: true,
        focus: "主技能",
        effect: "主技能｜其他技能等级不能高于它；提高伤害，强化暗器与雨落寒沙",
    },
    SkillMeta {
        slot: 6,
        name: "玉质冰肌",
        icon_key: "yu-zhi-bing-ji",
        priority: 6,
        is_main: false,
        focus: "防御",
        effect: "按等级提高防御力；含百毒不侵",
    },
    SkillMeta {
        slot: 7,
        name: "清歌妙舞",
        icon_key: "qing-ge-miao-wu",
        priority: 4,
        is_main: false,
        focus: "速度",
        effect: "按等级提高速度；含移形换影、飞花摘叶",
    },
];

/// 阴曹地府：主技能灵通术；任务力地府的伤害、群秒与辅助技能优先。
const DIFU_SKILLS: [SkillMeta; SKILL_SLOT_COUNT] = [
    SkillMeta {
        slot: 1,
        name: "拘魂诀",
        icon_key: "ju-hun-jue",
        priority: 4,
        is_main: false,
        focus: "辅助符术",
        effect: "含判官令、还阳术、尸气漫天；辅助与临时法防符",
    },
    SkillMeta {
        slot: 2,
        name: "幽冥术",
        icon_key: "you-ming-shu",
        priority: 3,
        is_main: false,
        focus: "群秒固伤",
        effect: "含阎罗令、锢魂术、黄泉之息；日常群秒/固伤核心",
    },
    SkillMeta {
        slot: 3,
        name: "灵通术",
        icon_key: "ling-tong-shu",
        priority: 1,
        is_main: true,
        focus: "主技能",
        effect: "主技能｜其他技能等级不能高于它；含堪察令、寡欲令",
    },
    SkillMeta {
        slot: 4,
        name: "九幽阴魂",
        icon_key: "jiu-you-yin-hun",
        priority: 6,
        is_main: false,
        focus: "灵力感知",
        effect: "按等级提高灵力；含幽冥鬼眼、冤魂不散，偏功能与 PK",
    },
    SkillMeta {
        slot: 5,
        name: "六道轮回",
        icon_key: "liu-dao-lun-hui",
        priority: 2,
        is_main: false,
        focus: "核心伤害",
        effect: "按等级提高伤害力；含魂飞魄散，力地府优先补满",
    },
    SkillMeta {
        slot: 6,
        name: "尸腐恶",
        icon_key: "shi-fu-e",
        priority: 7,
        is_main: false,
        focus: "防御",
        effect: "按等级提高防御力；含尸腐毒、修罗隐身，日常靠后",
    },
    SkillMeta {
        slot: 7,
        name: "无常步",
        icon_key: "wu-chang-bu",
        priority: 5,
        is_main: false,
        focus: "躲避",
        effect: "按等级提高躲避力；含杳无音讯，偏速度/功能",
    },
];

/// 化生寺：主技能小乘佛法；治疗与金刚增益优先，输出、回门技能靠后。
const HUASHENG_SKILLS: [SkillMeta; SKILL_SLOT_COUNT] = [
    SkillMeta {
        slot: 1,
        name: "诵经",
        icon_key: "song-jing",
        priority: 6,
        is_main: false,
        focus: "群秒",
        effect: "含唧唧歪歪；日常法系群秒/补伤害",
    },
    SkillMeta {
        slot: 2,
        name: "小乘佛法",
        icon_key: "xiao-cheng-fo-fa",
        priority: 1,
        is_main: true,
        focus: "主技能",
        effect: "主技能｜其他技能等级不能高于它；提高灵力与法防，含紫气东来",
    },
    SkillMeta {
        slot: 3,
        name: "佛光普照",
        icon_key: "fo-guang-pu-zhao",
        priority: 3,
        is_main: false,
        focus: "核心增益",
        effect: "含金刚护体、金刚护法、韦陀护法、一苇渡江、拈花妙指；核心增益",
    },
    SkillMeta {
        slot: 4,
        name: "大慈大悲",
        icon_key: "da-ci-da-bei",
        priority: 4,
        is_main: false,
        focus: "防御",
        effect: "按等级提高防御力；含我佛慈悲，兼顾救人",
    },
    SkillMeta {
        slot: 5,
        name: "金刚伏魔",
        icon_key: "jin-gang-fu-mo",
        priority: 5,
        is_main: false,
        focus: "伤害",
        effect: "按等级提高伤害力；含佛法无边，偏输出",
    },
    SkillMeta {
        slot: 6,
        name: "岐黄之术",
        icon_key: "qi-huang-zhi-shu",
        priority: 2,
        is_main: false,
        focus: "核心治疗",
        effect: "含推气过宫、活血、妙手回春、救死扶伤、舍生取义；核心治疗",
    },
    SkillMeta {
        slot: 7,
        name: "渡世步",
        icon_key: "du-shi-bu",
        priority: 7,
        is_main: false,
        focus: "躲避",
        effect: "按等级提高躲避力；含佛门普渡，日常最后再补",
    },
];

/// 龙宫：主技能九龙诀；龙卷群秒、面板伤害与龙附临时伤害符优先。
const LONGGONG_SKILLS: [SkillMeta; SKILL_SLOT_COUNT] = [
    SkillMeta {
        slot: 1,
        name: "呼风唤雨",
        icon_key: "hu-feng-huan-yu",
        priority: 2,
        is_main: false,
        focus: "核心群秒",
        effect: "含龙卷雨击；日常挂机核心群秒，等级越高伤害越高",
    },
    SkillMeta {
        slot: 2,
        name: "九龙诀",
        icon_key: "jiu-long-jue",
        priority: 1,
        is_main: true,
        focus: "主技能",
        effect: "主技能｜其他技能等级不能高于它；提高灵力与法伤法防，含解封、清心、二龙戏珠",
    },
    SkillMeta {
        slot: 3,
        name: "龙腾",
        icon_key: "long-teng",
        priority: 6,
        is_main: false,
        focus: "单秒",
        effect: "含龙腾单法；适合单点收尾或难度点杀",
    },
    SkillMeta {
        slot: 4,
        name: "逆鳞",
        icon_key: "ni-lin",
        priority: 5,
        is_main: false,
        focus: "防御",
        effect: "按等级提高防御力；含逆鳞，提升生存能力",
    },
    SkillMeta {
        slot: 5,
        name: "破浪诀",
        icon_key: "po-lang-jue",
        priority: 3,
        is_main: false,
        focus: "伤害",
        effect: "按等级提高伤害力；含神龙摆尾，伤害可转化为法伤",
    },
    SkillMeta {
        slot: 6,
        name: "游龙术",
        icon_key: "you-long-shu",
        priority: 7,
        is_main: false,
        focus: "躲避",
        effect: "按等级提高躲避力；含乘风破浪、水遁，偏功能与回门",
    },
    SkillMeta {
        slot: 7,
        name: "龙附",
        icon_key: "long-fu",
        priority: 4,
        is_main: false,
        focus: "临时符",
        effect: "含龙吟、龙啸九天、龙附；制作武器临时伤害符，也可卖符回本",
    },
];

const SECT_PROFILES: [SectProfile; 5] = [
    SectProfile {
        match_key: "凌波",
        primary_through: 3,
        secondary_through: 5,
        skills: &LINGBO_SKILLS,
    },
    SectProfile {
        match_key: "女儿",
        primary_through: 4,
        secondary_through: 6,
        skills: &NVER_SKILLS,
    },
    SectProfile {
        match_key: "地府",
        primary_through: 3,
        secondary_through: 6,
        skills: &DIFU_SKILLS,
    },
    SectProfile {
        match_key: "化生",
        primary_through: 3,
        secondary_through: 6,
        skills: &HUASHENG_SKILLS,
    },
    SectProfile {
        match_key: "龙宫",
        primary_through: 3,
        secondary_through: 6,
        skills: &LONGGONG_SKILLS,
    },
];

/// Definitions ordered by guide priority (the first entry is the main skill).
pub fn definitions_for_sect(sect: &str) -> Vec<SkillDefinition> {
    if let Some(profile) = SECT_PROFILES
        .iter()
        .find(|profile| sect.contains(profile.match_key))
    {
        let mut definitions: Vec<SkillDefinition> = profile
            .skills
            .iter()
            .map(|meta| SkillDefinition {
                slot: meta.slot,
                name: meta.name.to_string(),
                icon_key: Some(meta.icon_key),
                priority: meta.priority,
                is_main: meta.is_main,
                tier: profile.tier_for(meta.priority),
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
                tier: SkillTier::Unknown,
                focus: "通用",
                effect: "该门派的图标、名称和攻略顺序尚未内置，暂按截图读序显示",
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names_for(sect: &str) -> Vec<&'static str> {
        let definitions = definitions_for_sect(sect);
        // `SkillDefinition.name` owns a String; compare through a temporary lookup so the
        // expectations below stay readable and independent of allocations.
        let mut result = Vec::new();
        for definition in definitions {
            let meta = SECT_PROFILES
                .iter()
                .flat_map(|profile| profile.skills.iter())
                .find(|meta| meta.name == definition.name)
                .expect("known sect definition must come from a profile");
            result.push(meta.name);
        }
        result
    }

    #[test]
    fn lingbo_is_ordered_by_daily_growth_priority() {
        let definitions = definitions_for_sect("凌波城");
        assert_eq!(
            names_for("凌波城"),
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
    fn new_sects_are_ordered_by_their_guide_priority_with_main_first() {
        let cases = [
            (
                "女儿村",
                "毒经",
                5,
                vec![
                    "毒经",
                    "沉鱼落雁",
                    "闭月羞花",
                    "清歌妙舞",
                    "香飘兰麝",
                    "玉质冰肌",
                    "倾国倾城",
                ],
            ),
            (
                "阴曹地府",
                "灵通术",
                3,
                vec![
                    "灵通术",
                    "六道轮回",
                    "幽冥术",
                    "拘魂诀",
                    "无常步",
                    "九幽阴魂",
                    "尸腐恶",
                ],
            ),
            (
                "化生寺",
                "小乘佛法",
                2,
                vec![
                    "小乘佛法",
                    "岐黄之术",
                    "佛光普照",
                    "大慈大悲",
                    "金刚伏魔",
                    "诵经",
                    "渡世步",
                ],
            ),
            (
                "龙宫",
                "九龙诀",
                2,
                vec![
                    "九龙诀",
                    "呼风唤雨",
                    "破浪诀",
                    "龙附",
                    "逆鳞",
                    "龙腾",
                    "游龙术",
                ],
            ),
        ];
        for (sect, main_name, main_slot, expected_names) in cases {
            let definitions = definitions_for_sect(sect);
            assert_eq!(names_for(sect), expected_names, "{sect}");
            assert_eq!(definitions.len(), SKILL_SLOT_COUNT);
            assert_eq!(definitions[0].name, main_name);
            assert_eq!(definitions[0].slot, main_slot);
            assert!(definitions[0].is_main);
            assert_eq!(definitions[0].priority, 1);
            assert!(definitions
                .iter()
                .skip(1)
                .all(|definition| !definition.is_main));
            assert_eq!(
                definitions
                    .iter()
                    .map(|definition| definition.priority)
                    .collect::<Vec<_>>(),
                vec![1, 2, 3, 4, 5, 6, 7]
            );
        }
    }

    #[test]
    fn every_built_in_sect_has_one_icon_per_visual_slot_and_one_main_skill() {
        assert_eq!(SECT_PROFILES.len(), 5);
        for profile in &SECT_PROFILES {
            let definitions = definitions_for_sect(profile.match_key);
            assert_eq!(definitions.len(), SKILL_SLOT_COUNT);
            let mut slots: Vec<u8> = definitions
                .iter()
                .map(|definition| definition.slot)
                .collect();
            slots.sort_unstable();
            assert_eq!(slots, vec![1, 2, 3, 4, 5, 6, 7]);
            assert_eq!(
                definitions
                    .iter()
                    .filter(|definition| definition.is_main)
                    .count(),
                1
            );
            assert!(definitions
                .iter()
                .all(|definition| definition.icon_key.is_some()));
            for definition in &definitions {
                assert!(!definition.name.trim().is_empty());
                assert!(!definition.focus.trim().is_empty());
                assert!(!definition.effect.trim().is_empty());
            }
            let mut priorities: Vec<u8> = definitions
                .iter()
                .map(|definition| definition.priority)
                .collect();
            priorities.sort_unstable();
            assert_eq!(priorities, vec![1, 2, 3, 4, 5, 6, 7]);
        }
    }

    #[test]
    fn every_built_in_icon_key_is_unique() {
        let mut keys: Vec<&str> = SECT_PROFILES
            .iter()
            .flat_map(|profile| profile.skills.iter())
            .map(|meta| meta.icon_key)
            .collect();
        keys.sort_unstable();
        let count = keys.len();
        keys.dedup();
        assert_eq!(keys.len(), count);
        assert_eq!(count, 5 * SKILL_SLOT_COUNT);
    }

    #[test]
    fn skill_tiers_label_the_priority_groups() {
        use SkillTier::{Primary, Secondary, Unnecessary};

        let cases = [
            (
                "凌波城",
                vec![
                    Primary,
                    Primary,
                    Primary,
                    Secondary,
                    Secondary,
                    Unnecessary,
                    Unnecessary,
                ],
            ),
            (
                "女儿村",
                vec![
                    Primary,
                    Primary,
                    Primary,
                    Primary,
                    Secondary,
                    Secondary,
                    Unnecessary,
                ],
            ),
            (
                "阴曹地府",
                vec![
                    Primary,
                    Primary,
                    Primary,
                    Secondary,
                    Secondary,
                    Secondary,
                    Unnecessary,
                ],
            ),
            (
                "化生寺",
                vec![
                    Primary,
                    Primary,
                    Primary,
                    Secondary,
                    Secondary,
                    Secondary,
                    Unnecessary,
                ],
            ),
            (
                "龙宫",
                vec![
                    Primary,
                    Primary,
                    Primary,
                    Secondary,
                    Secondary,
                    Secondary,
                    Unnecessary,
                ],
            ),
        ];
        for (sect, expected) in cases {
            let definitions = definitions_for_sect(sect);
            let tiers: Vec<SkillTier> = definitions
                .iter()
                .map(|definition| definition.tier)
                .collect();
            assert_eq!(tiers, expected, "{sect}");
            assert_eq!(definitions[0].tier, Primary, "{sect}");
            assert!(definitions
                .iter()
                .all(|definition| definition.tier != SkillTier::Unknown));
        }

        assert_eq!(SkillTier::Primary.label(), "主要");
        assert_eq!(SkillTier::Secondary.label(), "次要");
        assert_eq!(SkillTier::Unnecessary.label(), "不必要");
        assert!(definitions_for_sect("天宫")
            .iter()
            .all(|definition| definition.tier == SkillTier::Unknown));
    }

    #[test]
    fn sect_name_aliases_use_the_same_profile() {
        assert_eq!(
            definitions_for_sect("阴曹地府"),
            definitions_for_sect("地府")
        );
        assert_eq!(
            definitions_for_sect("女儿村"),
            definitions_for_sect("女儿村 ")
        );
        assert_eq!(definitions_for_sect("化生寺"), definitions_for_sect("化生"));
        assert_eq!(
            definitions_for_sect("龙宫"),
            definitions_for_sect("东海龙宫")
        );
    }

    #[test]
    fn unknown_sects_fall_back_to_neutral_slots_without_main_cap() {
        let definitions = definitions_for_sect("天宫");
        assert_eq!(definitions.len(), 7);
        assert_eq!(definitions[0].name, "技能 1");
        assert!(definitions.iter().all(|definition| !definition.is_main));
        assert!(definitions
            .iter()
            .all(|definition| definition.icon_key.is_none()));
    }
}
