use crate::game_data::{
    AUTO_SKILL_CAP, AUTO_SKILL_OFFSET, LEVEL_EXP, MAX_CHARACTER_LEVEL, MAX_SKILL_LEVEL, SKILL_COST,
    SKILL_SLOT_COUNT,
};
use crate::models::{Character, SkillGate, SkillPlan, SkillTargetMode, UpgradePlan};
use crate::skills::{definitions_for_sect, SkillTier};

pub const SKILL_GATE_REQUIRED_COUNT: u32 = 5;

/// Skill level needed before the next level-up while the character is in the 30–120 window.
///
/// The game applies the requirement at each pre-upgrade character level `L`:
/// `required = L - floor(L / 5) - 10`. The requirement is non-decreasing, so a plan needs
/// the threshold at the last constrained pre-upgrade level. Examples for reaching a target:
/// 50→30, 69→45, 89→61, 109→77, 120→86, 121→86. The first checked step is 30 → 31;
/// levels below 30 and above 120 introduce no new requirement.
pub fn skill_gate_required_level(current_level: u32, target_level: u32) -> Option<u32> {
    if target_level <= current_level {
        return None;
    }
    let first_pre_upgrade_level = current_level.max(30);
    let last_pre_upgrade_level = target_level.saturating_sub(1).min(120);
    (first_pre_upgrade_level <= last_pre_upgrade_level)
        .then_some(last_pre_upgrade_level - last_pre_upgrade_level / 5 - 10)
}

/// Build a complete, side-effect-free upgrade plan from the numbers currently held for a character.
///
/// Experience target = character level-up cost + all seven sect skills raised to the skill target.
/// Reserve target = the money cost of those sect-skill upgrades, compared only with 储备金.
pub fn calculate_plan(character: &Character) -> Result<UpgradePlan, String> {
    if !(1..=MAX_CHARACTER_LEVEL).contains(&character.level) {
        return Err(format!("当前等级必须在 1–{MAX_CHARACTER_LEVEL} 之间"));
    }
    if !(1..=MAX_CHARACTER_LEVEL).contains(&character.target_level) {
        return Err(format!("目标等级必须在 1–{MAX_CHARACTER_LEVEL} 之间"));
    }
    if character.target_level < character.level {
        return Err(format!(
            "目标等级不能低于当前等级（当前 {} 级）",
            character.level
        ));
    }

    let skill_target = match character.target_skill_mode {
        SkillTargetMode::Auto => (character.target_level + AUTO_SKILL_OFFSET).min(AUTO_SKILL_CAP),
        SkillTargetMode::Custom => {
            if character.custom_skill_target > MAX_SKILL_LEVEL {
                return Err(format!("技能目标不能超过 {MAX_SKILL_LEVEL} 级"));
            }
            character.custom_skill_target
        }
    };
    if !character.skill_targets.is_empty() {
        if character.skill_targets.len() != SKILL_SLOT_COUNT {
            return Err(format!("单项技能目标需要 {SKILL_SLOT_COUNT} 项"));
        }
        if character
            .skill_targets
            .iter()
            .any(|target| *target > MAX_SKILL_LEVEL)
        {
            return Err(format!("技能目标不能超过 {MAX_SKILL_LEVEL} 级"));
        }
    }

    if character.skills.len() != SKILL_SLOT_COUNT {
        return Err(format!("需要 {SKILL_SLOT_COUNT} 项师门技能等级"));
    }
    let mut seen_slots = [false; SKILL_SLOT_COUNT];
    for skill in &character.skills {
        if skill.slot == 0 || skill.slot as usize > SKILL_SLOT_COUNT {
            return Err("技能栏位编号应在 1–7 之间".into());
        }
        if seen_slots[skill.slot as usize - 1] {
            return Err("技能栏位编号不能重复".into());
        }
        seen_slots[skill.slot as usize - 1] = true;
        if skill.level > MAX_SKILL_LEVEL {
            return Err(format!("单项技能等级不能超过 {MAX_SKILL_LEVEL} 级"));
        }
    }

    let character_exp_needed: u64 = LEVEL_EXP
        [character.level as usize..character.target_level as usize]
        .iter()
        .sum();

    let definitions = definitions_for_sect(&character.sect);
    let highest_current_level = character
        .skills
        .iter()
        .map(|skill| skill.level)
        .max()
        .unwrap_or(0);
    let requested_target_for_slot = |slot: u8| -> u32 {
        if character.skill_targets.len() == SKILL_SLOT_COUNT {
            character.skill_targets[slot as usize - 1]
        } else {
            skill_target
        }
    };
    // 其他技能不能高于主技能。若截图/手填数据里已有技能超过主技能，先把主技能补到那个等级；
    // 同时主技能本身的目标也不能低于最高当前技能。每个技能都可以有自己的目标等级。
    let main_skill_target = definitions
        .iter()
        .find(|definition| definition.is_main)
        .map(|definition| requested_target_for_slot(definition.slot).max(highest_current_level));

    let mut skills: Vec<SkillPlan> = character
        .skills
        .iter()
        .map(|skill| {
            let definition = definitions
                .iter()
                .find(|definition| definition.slot == skill.slot);
            let is_main = definition.is_some_and(|definition| definition.is_main);
            let requested_target = requested_target_for_slot(skill.slot);
            let effective_target = if is_main {
                main_skill_target.unwrap_or(requested_target)
            } else {
                // 有主技能时，任何其他技能的最终目标都被主技能压住；没有门派档案时按通用规则。
                skill
                    .level
                    .max(requested_target)
                    .min(main_skill_target.unwrap_or(MAX_SKILL_LEVEL))
            }
            .max(skill.level);
            let mut exp_needed = 0u64;
            let mut reserve_needed = 0u64;
            for level in skill.level..effective_target {
                let step = SKILL_COST[level as usize];
                exp_needed += step.exp;
                reserve_needed += step.money;
            }
            SkillPlan {
                slot: skill.slot,
                name: definition
                    .map(|definition| definition.name.clone())
                    .unwrap_or_else(|| format!("技能 {}", skill.slot)),
                icon_key: definition
                    .and_then(|definition| definition.icon_key)
                    .map(str::to_string),
                priority: definition
                    .map(|definition| definition.priority)
                    .unwrap_or(skill.slot),
                is_main,
                tier: definition
                    .map(|definition| definition.tier)
                    .unwrap_or(SkillTier::Unknown),
                focus: definition
                    .map(|definition| definition.focus.to_string())
                    .unwrap_or_else(|| "通用".to_string()),
                effect: definition
                    .map(|definition| definition.effect.to_string())
                    .unwrap_or_else(|| "该门派的技能档案尚未内置".to_string()),
                current_level: skill.level,
                requested_target,
                effective_target,
                levels_gained: effective_target - skill.level,
                exp_needed,
                reserve_needed,
            }
        })
        .collect();
    // Rendered in guide order: main skill first, then the remaining priorities.
    skills.sort_by_key(|skill| (skill.priority, skill.slot));

    let skill_exp_needed: u64 = skills.iter().map(|skill| skill.exp_needed).sum();
    let skill_reserve_needed: u64 = skills.iter().map(|skill| skill.reserve_needed).sum();
    let skill_gate =
        skill_gate_required_level(character.level, character.target_level).map(|required_level| {
            let qualified_count = skills
                .iter()
                .filter(|skill| skill.effective_target >= required_level)
                .count() as u32;
            SkillGate {
                through_level: character.target_level.min(121),
                required_level,
                required_count: SKILL_GATE_REQUIRED_COUNT,
                qualified_count,
                met: qualified_count >= SKILL_GATE_REQUIRED_COUNT,
            }
        });
    let total_exp_needed = character_exp_needed.saturating_add(skill_exp_needed);
    let exp_shortfall = total_exp_needed.saturating_sub(character.current_exp);
    let exp_surplus = character.current_exp.saturating_sub(total_exp_needed);
    let reserve_shortfall = skill_reserve_needed.saturating_sub(character.reserve);
    let reserve_surplus = character.reserve.saturating_sub(skill_reserve_needed);

    Ok(UpgradePlan {
        target_level: character.target_level,
        current_level: character.level,
        skill_target,
        skill_target_auto: character.target_skill_mode == SkillTargetMode::Auto
            && character.skill_targets.is_empty(),
        main_skill_target,
        skill_gate,
        character_exp_needed,
        skill_exp_needed,
        total_exp_needed,
        exp_owned: character.current_exp,
        exp_shortfall,
        exp_surplus,
        skill_reserve_needed,
        reserve_owned: character.reserve,
        reserve_shortfall,
        reserve_surplus,
        skills,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Character {
        Character::demo(1)
    }

    #[test]
    fn sample_to_69_matches_official_calculator_values() {
        let plan = calculate_plan(&sample()).unwrap();
        assert_eq!(plan.skill_target, 79);
        assert_eq!(plan.character_exp_needed, 16_642_494);
        assert_eq!(plan.skill_exp_needed, 29_194_825);
        assert_eq!(plan.total_exp_needed, 45_837_319);
        assert_eq!(plan.exp_owned, 9_794_377);
        assert_eq!(plan.exp_shortfall, 36_042_942);
        assert_eq!(plan.skill_reserve_needed, 10_968_931);
        assert_eq!(plan.reserve_owned, 65_999);
        assert_eq!(plan.reserve_shortfall, 10_902_932);
        assert_eq!(plan.exp_surplus, 0);
        assert_eq!(plan.reserve_surplus, 0);
    }

    #[test]
    fn per_skill_totals_add_up_to_the_summary() {
        let plan = calculate_plan(&sample()).unwrap();
        assert_eq!(plan.skills.len(), 7);
        assert_eq!(
            plan.skills
                .iter()
                .map(|skill| skill.exp_needed)
                .sum::<u64>(),
            plan.skill_exp_needed
        );
        assert_eq!(
            plan.skills
                .iter()
                .map(|skill| skill.reserve_needed)
                .sum::<u64>(),
            plan.skill_reserve_needed
        );
        let levels: Vec<u32> = plan
            .skills
            .iter()
            .map(|skill| skill.current_level)
            .collect();
        // Priority order: main, output, hit, defence, spirit, support, survival.
        assert_eq!(levels, vec![65, 65, 59, 40, 40, 20, 30]);
    }

    #[test]
    fn skills_are_sorted_by_guide_priority_with_main_first() {
        let plan = calculate_plan(&sample()).unwrap();
        let names: Vec<&str> = plan
            .skills
            .iter()
            .map(|skill| skill.name.as_str())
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
        assert!(plan.skills[0].is_main);
        assert_eq!(plan.skills[0].priority, 1);
        assert_eq!(plan.skills[0].icon_key.as_deref(), Some("tiandi-wuji"));
        assert_eq!(plan.skills[0].focus, "主技能");
        assert_eq!(plan.skills[0].tier, SkillTier::Primary);
        assert_eq!(plan.main_skill_target, Some(79));
        assert!(plan.skills.iter().skip(1).all(|skill| !skill.is_main));
        assert_eq!(
            plan.skills
                .iter()
                .map(|skill| skill.priority)
                .collect::<Vec<_>>(),
            vec![1, 2, 3, 4, 5, 6, 7]
        );
        assert_eq!(
            plan.skills
                .iter()
                .map(|skill| skill.tier)
                .collect::<Vec<_>>(),
            vec![
                SkillTier::Primary,
                SkillTier::Primary,
                SkillTier::Primary,
                SkillTier::Secondary,
                SkillTier::Secondary,
                SkillTier::Unnecessary,
                SkillTier::Unnecessary,
            ]
        );
    }

    #[test]
    fn main_skill_catches_up_when_another_skill_is_higher() {
        let mut character = sample();
        character.target_level = 55; // auto skill target 65
                                     // Deliberately make 九转玄功 (slot 2 / priority 7) 70, above the 65 main skill.
        character
            .skills
            .iter_mut()
            .find(|skill| skill.slot == 2)
            .unwrap()
            .level = 70;
        let plan = calculate_plan(&character).unwrap();
        let main = plan.skills.iter().find(|skill| skill.is_main).unwrap();
        assert_eq!(plan.skill_target, 65);
        assert_eq!(plan.main_skill_target, Some(70));
        assert_eq!(main.name, "天地无极");
        assert_eq!(main.current_level, 65);
        assert_eq!(main.effective_target, 70);
        assert_eq!(main.levels_gained, 5);
        let expected_main_exp: u64 = SKILL_COST[65..70].iter().map(|step| step.exp).sum();
        assert_eq!(main.exp_needed, expected_main_exp);
        // The higher non-main skill is already at the target and never gets a downgrade.
        let jiuzhuan = plan
            .skills
            .iter()
            .find(|skill| skill.name == "九转玄功")
            .unwrap();
        assert_eq!(jiuzhuan.effective_target, 70);
        assert_eq!(jiuzhuan.exp_needed, 0);
        // Invariant: no other skill's final target is above the main skill's final target.
        for skill in plan.skills.iter().filter(|skill| !skill.is_main) {
            assert!(skill.effective_target <= main.effective_target);
        }
    }

    #[test]
    fn all_final_targets_respect_the_main_skill_cap() {
        for target_level in [55, 69, 89, 129] {
            for custom in [None, Some(50), Some(80), Some(150)] {
                let mut character = sample();
                character.target_level = target_level;
                if let Some(custom_target) = custom {
                    character.target_skill_mode = SkillTargetMode::Custom;
                    character.custom_skill_target = custom_target;
                }
                let plan = calculate_plan(&character).unwrap();
                let main = plan
                    .skills
                    .iter()
                    .find(|skill| skill.is_main)
                    .expect("Lingbo main skill");
                assert!(main.effective_target >= main.current_level);
                for skill in plan.skills.iter().filter(|skill| !skill.is_main) {
                    assert!(
                        skill.effective_target <= main.effective_target,
                        "{} {} > main {}",
                        skill.name,
                        skill.effective_target,
                        main.effective_target
                    );
                }
            }
        }
    }

    #[test]
    fn each_new_sect_uses_its_own_main_skill_cap() {
        let cases = [
            ("女儿村", "毒经", 5),
            ("阴曹地府", "灵通术", 3),
            ("化生寺", "小乘佛法", 2),
            ("龙宫", "九龙诀", 2),
        ];
        for (sect, main_name, main_slot) in cases {
            let mut character = sample();
            character.sect = sect.into();
            character.target_level = 55; // auto skill target = 65
            for skill in &mut character.skills {
                skill.level = 40;
            }
            // The first visual slot is 70 for all four cases, above the main skill at 40.
            character.skills[0].level = 70;
            let plan = calculate_plan(&character).unwrap();
            let main = plan.skills.first().unwrap();
            assert_eq!(plan.skill_target, 65, "{sect}");
            assert_eq!(main.name, main_name, "{sect}");
            assert_eq!(main.slot, main_slot, "{sect}");
            assert!(main.is_main, "{sect}");
            assert_eq!(main.priority, 1, "{sect}");
            assert_eq!(main.current_level, 40, "{sect}");
            assert_eq!(plan.main_skill_target, Some(70), "{sect}");
            assert_eq!(main.effective_target, 70, "{sect}");
            for skill in plan.skills.iter().skip(1) {
                assert!(
                    skill.effective_target <= main.effective_target,
                    "{sect}: {} {} > main {}",
                    skill.name,
                    skill.effective_target,
                    main.effective_target
                );
            }
            let high_other = plan
                .skills
                .iter()
                .find(|skill| skill.current_level == 70)
                .unwrap();
            assert_eq!(high_other.levels_gained, 0, "{sect}");
        }
    }

    #[test]
    fn unknown_sect_uses_neutral_skill_labels() {
        let mut character = sample();
        character.sect = "天宫".into();
        let plan = calculate_plan(&character).unwrap();
        assert_eq!(plan.main_skill_target, None);
        assert_eq!(
            plan.skills
                .iter()
                .map(|skill| skill.name.as_str())
                .collect::<Vec<_>>(),
            vec![
                "技能 1", "技能 2", "技能 3", "技能 4", "技能 5", "技能 6", "技能 7"
            ]
        );
        assert!(plan.skills.iter().all(|skill| skill.icon_key.is_none()));
        assert!(plan
            .skills
            .iter()
            .all(|skill| skill.tier == SkillTier::Unknown));
    }

    #[test]
    fn auto_target_caps_at_150_for_high_level_goals() {
        let mut character = sample();
        character.target_level = 175;
        let plan = calculate_plan(&character).unwrap();
        assert_eq!(plan.skill_target, 150);
        assert_eq!(plan.character_exp_needed, 9_197_194_640);
        // Official cumulative 0→180 skill costs for seven skills are 4,616,640,002 exp
        // and 1,488,215,688 money; the default cap stays at the pre-ascension 150 ceiling.
        assert!(plan.skill_exp_needed > 0);
        assert!(plan.skill_reserve_needed > 0);
    }

    #[test]
    fn custom_skill_target_allows_180() {
        let mut character = sample();
        character.target_level = 175;
        character.target_skill_mode = SkillTargetMode::Custom;
        character.custom_skill_target = 180;
        let plan = calculate_plan(&character).unwrap();
        assert_eq!(plan.skill_target, 180);
        assert_eq!(plan.skill_exp_needed, 4_616_640_002);
        assert_eq!(plan.skill_reserve_needed, 1_488_215_688);
        assert_eq!(plan.total_exp_needed, 13_813_834_642);
    }

    #[test]
    fn per_skill_targets_raise_only_the_chosen_skills() {
        let mut character = sample();
        character.target_level = 70;
        character.target_skill_mode = SkillTargetMode::Custom;
        // Visual slot order: only the three primary-tagged skills (slots 4, 5 and 7) move to 80;
        // the other four stay at their current levels.
        character.skill_targets = vec![20, 30, 40, 80, 80, 40, 80];
        let plan = calculate_plan(&character).unwrap();

        assert_eq!(
            plan.skills
                .iter()
                .map(|skill| skill.requested_target)
                .collect::<Vec<_>>(),
            vec![80, 80, 80, 40, 40, 20, 30]
        );
        assert_eq!(
            plan.skills
                .iter()
                .map(|skill| skill.effective_target)
                .collect::<Vec<_>>(),
            vec![80, 80, 80, 40, 40, 20, 30]
        );
        assert_eq!(
            plan.skills
                .iter()
                .map(|skill| skill.levels_gained)
                .collect::<Vec<_>>(),
            vec![15, 15, 21, 0, 0, 0, 0]
        );
        assert_eq!(plan.main_skill_target, Some(80));
        assert_eq!(plan.skill_exp_needed, 10_573_219);
        assert_eq!(plan.skill_reserve_needed, 3_964_938);
        assert_eq!(plan.total_exp_needed, 28_864_633);
        assert!(!plan.skill_target_auto);
    }

    #[test]
    fn a_single_target_above_the_main_cap_is_clamped_but_still_reported() {
        let mut character = sample();
        character.target_level = 55;
        character.target_skill_mode = SkillTargetMode::Custom;
        // 武神显圣 (slot 1, non-main) asks for 90 while the main skill keeps its own target at 70.
        character.skill_targets = vec![90, 65, 65, 65, 70, 65, 65];
        let plan = calculate_plan(&character).unwrap();

        let wushen = plan
            .skills
            .iter()
            .find(|skill| skill.name == "武神显圣")
            .unwrap();
        assert_eq!(wushen.requested_target, 90);
        assert_eq!(wushen.effective_target, 70);
        assert_eq!(plan.main_skill_target, Some(70));
        assert_eq!(
            plan.skills
                .iter()
                .map(|skill| skill.effective_target)
                .collect::<Vec<_>>(),
            vec![70, 65, 65, 65, 65, 70, 65]
        );
        for skill in plan.skills.iter().filter(|skill| !skill.is_main) {
            assert!(skill.effective_target <= 70);
        }
    }

    #[test]
    fn malformed_per_skill_targets_are_rejected() {
        let mut character = sample();
        character.skill_targets = vec![80, 80];
        assert!(calculate_plan(&character)
            .unwrap_err()
            .contains("单项技能目标需要 7 项"));

        character.skill_targets = vec![80, 80, 80, 80, 80, 80, 181];
        assert!(calculate_plan(&character).unwrap_err().contains("180"));
    }

    #[test]
    fn skill_gate_uses_the_last_constrained_pre_upgrade_level() {
        let cases = [
            (10, 21, None),
            (10, 30, None),
            (10, 31, Some(14)),
            (29, 30, None),
            (29, 31, Some(14)),
            (30, 31, Some(14)),
            (10, 50, Some(30)),
            (10, 69, Some(45)),
            (10, 89, Some(61)),
            (10, 109, Some(77)),
            (10, 120, Some(86)),
            (10, 121, Some(86)),
            (119, 120, Some(86)),
            (120, 121, Some(86)),
            (120, 130, Some(86)),
            (20, 50, Some(30)),
            (55, 70, Some(46)),
            (10, 19, None),
            (10, 20, None),
            (121, 130, None),
        ];
        for (current_level, target_level, expected) in cases {
            assert_eq!(
                skill_gate_required_level(current_level, target_level),
                expected,
                "{current_level} → {target_level}"
            );
        }
    }

    #[test]
    fn upgrade_plan_reports_the_skill_gate_and_missing_count() {
        let mut character = sample();
        character.target_level = 70;
        character.target_skill_mode = SkillTargetMode::Custom;
        // Three primary skills at 80, the rest at their current levels.
        character.skill_targets = vec![20, 30, 40, 80, 80, 40, 80];
        let plan = calculate_plan(&character).unwrap();
        let gate = plan.skill_gate.expect("70 级需要技能门槛");
        assert_eq!(gate.through_level, 70);
        assert_eq!(gate.required_level, 46);
        assert_eq!(gate.required_count, 5);
        assert_eq!(gate.qualified_count, 3);
        assert!(!gate.met);

        // Raise the next two skills in guide order (啸傲 and 诛魔) to the threshold.
        character.skill_targets = vec![20, 30, 46, 80, 80, 46, 80];
        let plan = calculate_plan(&character).unwrap();
        let gate = plan.skill_gate.expect("70 级需要技能门槛");
        assert_eq!(gate.qualified_count, 5);
        assert!(gate.met);
        assert_eq!(plan.skill_exp_needed, 10_971_611);
        assert_eq!(plan.skill_reserve_needed, 4_114_330);
        assert_eq!(plan.total_exp_needed, 29_263_025);
    }

    #[test]
    fn skill_gate_is_absent_below_thirty() {
        let mut character = sample();
        character.level = 10;
        character.target_level = 30;
        let plan = calculate_plan(&character).unwrap();
        assert!(plan.skill_gate.is_none());
    }

    #[test]
    fn skill_gate_still_applies_to_the_step_from_120_to_121() {
        let mut character = sample();
        character.level = 120;
        character.target_level = 130;
        let plan = calculate_plan(&character).unwrap();
        let gate = plan.skill_gate.expect("120 → 121 仍需要技能门槛");
        assert_eq!(gate.required_level, 86);
        assert_eq!(gate.through_level, 121);
    }

    #[test]
    fn enough_resources_never_produce_negative_shortfalls() {
        let mut character = sample();
        character.current_exp = 99_000_000;
        character.reserve = 20_000_000;
        let plan = calculate_plan(&character).unwrap();
        assert_eq!(plan.exp_shortfall, 0);
        assert_eq!(plan.reserve_shortfall, 0);
        assert_eq!(plan.exp_surplus, 99_000_000 - plan.total_exp_needed);
        assert_eq!(plan.reserve_surplus, 20_000_000 - plan.skill_reserve_needed);
    }

    #[test]
    fn invalid_targets_are_rejected() {
        let mut character = sample();
        character.target_level = 54;
        assert!(calculate_plan(&character).unwrap_err().contains("不能低于"));
        character.target_level = 176;
        assert!(calculate_plan(&character).unwrap_err().contains("175"));
        character.target_level = 69;
        character.custom_skill_target = 181;
        character.target_skill_mode = SkillTargetMode::Custom;
        assert!(calculate_plan(&character).unwrap_err().contains("180"));
    }

    #[test]
    fn cash_is_never_folded_into_reserve() {
        let mut character = sample();
        character.cash = 1_000_000_000;
        let plan = calculate_plan(&character).unwrap();
        assert_eq!(plan.reserve_owned, 65_999);
        assert_eq!(plan.reserve_shortfall, 10_902_932);
    }
}
