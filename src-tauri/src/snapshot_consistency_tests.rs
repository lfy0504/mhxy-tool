use crate::game_data::{LEVEL_EXP, SKILL_COST};
use serde_json::Value;

fn snapshot() -> Value {
    serde_json::from_str(include_str!("../../scripts/official-snapshot.json"))
        .expect("local official snapshot must be valid JSON")
}

#[test]
fn compiled_tables_match_the_local_api_snapshot() {
    let snapshot = snapshot();
    assert_eq!(snapshot["schema"].as_u64(), Some(2));
    assert_eq!(
        snapshot["api_base"].as_str(),
        Some("https://xyqtransfer.webapp.163.com")
    );
    assert_eq!(
        snapshot["endpoints"]["character"].as_str(),
        Some("/api/get_role_need_exp_to_grade")
    );
    assert_eq!(
        snapshot["endpoints"]["skill"].as_str(),
        Some("/api/get_school_skill_upgrade_need")
    );
    assert!(snapshot["fetched_at"]
        .as_str()
        .is_some_and(|value| value.len() >= 10));

    let levels = snapshot["levels"]
        .as_object()
        .expect("snapshot levels must be an object");
    assert_eq!(levels.len(), LEVEL_EXP.len());
    for (level, expected) in LEVEL_EXP.iter().enumerate() {
        let cached = levels
            .get(&level.to_string())
            .and_then(Value::as_u64)
            .unwrap_or_else(|| panic!("snapshot is missing level {level}"));
        assert_eq!(cached, *expected, "level {level} → {}", level + 1);
    }

    let skills = snapshot["skills"]
        .as_object()
        .expect("snapshot skills must be an object");
    assert_eq!(skills.len(), SKILL_COST.len());
    for (level, expected) in SKILL_COST.iter().enumerate() {
        let cached = skills
            .get(&level.to_string())
            .and_then(Value::as_object)
            .unwrap_or_else(|| panic!("snapshot is missing skill level {level}"));
        assert_eq!(
            cached.get("exp").and_then(Value::as_u64),
            Some(expected.exp),
            "skill {level} → {} exp",
            level + 1
        );
        assert_eq!(
            cached.get("money").and_then(Value::as_u64),
            Some(expected.money),
            "skill {level} → {} money",
            level + 1
        );
    }
}

#[test]
fn api_range_totals_match_the_cached_per_level_rows() {
    // Live range responses from the two official JSONP endpoints on 2026-12-25.
    assert_eq!(LEVEL_EXP[55..175].iter().sum::<u64>(), 9_197_194_640);
    assert_eq!(LEVEL_EXP.iter().sum::<u64>(), 9_208_633_738);
    assert_eq!(
        (SKILL_COST[1].exp, SKILL_COST[1].money),
        (0, 12),
        "skill 1 → 2"
    );
    assert_eq!(
        SKILL_COST.iter().map(|step| step.exp).sum::<u64>(),
        660_314_302
    );
    assert_eq!(
        SKILL_COST.iter().map(|step| step.money).sum::<u64>(),
        212_923_395
    );
}
