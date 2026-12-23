use crate::game_data::{
    AUTO_SKILL_CAP, AUTO_SKILL_OFFSET, LEVEL_EXP, MAX_CHARACTER_LEVEL, MAX_SKILL_LEVEL, SKILL_COST,
    SKILL_SLOT_COUNT,
};
use crate::models::{Character, SkillPlan, SkillTargetMode, UpgradePlan};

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

    let mut skills: Vec<SkillPlan> = character
        .skills
        .iter()
        .map(|skill| {
            let effective_target = skill.level.max(skill_target);
            let mut exp_needed = 0u64;
            let mut reserve_needed = 0u64;
            for level in skill.level..effective_target {
                let step = SKILL_COST[level as usize];
                exp_needed += step.exp;
                reserve_needed += step.money;
            }
            SkillPlan {
                slot: skill.slot,
                current_level: skill.level,
                effective_target,
                levels_gained: effective_target - skill.level,
                exp_needed,
                reserve_needed,
            }
        })
        .collect();
    skills.sort_by_key(|skill| skill.slot);

    let skill_exp_needed: u64 = skills.iter().map(|skill| skill.exp_needed).sum();
    let skill_reserve_needed: u64 = skills.iter().map(|skill| skill.reserve_needed).sum();
    let total_exp_needed = character_exp_needed.saturating_add(skill_exp_needed);
    let exp_shortfall = total_exp_needed.saturating_sub(character.current_exp);
    let exp_surplus = character.current_exp.saturating_sub(total_exp_needed);
    let reserve_shortfall = skill_reserve_needed.saturating_sub(character.reserve);
    let reserve_surplus = character.reserve.saturating_sub(skill_reserve_needed);

    Ok(UpgradePlan {
        target_level: character.target_level,
        current_level: character.level,
        skill_target,
        skill_target_auto: character.target_skill_mode == SkillTargetMode::Auto,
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
        assert_eq!(levels, vec![20, 30, 40, 65, 65, 40, 59]);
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
