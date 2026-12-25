export type CompactAmount = {
  value: string;
  unit: "" | "万" | "亿";
};

/** A readable Chinese compact amount plus exact digits. */
export function compactAmount(amount: number): CompactAmount {
  if (amount >= 100_000_000) {
    return {
      value: (amount / 100_000_000).toLocaleString("zh-CN", {
        minimumFractionDigits: 2,
        maximumFractionDigits: 2,
      }),
      unit: "亿",
    };
  }
  if (amount >= 10_000) {
    return {
      value: (amount / 10_000).toLocaleString("zh-CN", {
        minimumFractionDigits: 2,
        maximumFractionDigits: 2,
      }),
      unit: "万",
    };
  }
  return { value: amount.toLocaleString("zh-CN"), unit: "" };
}

export function exactNumber(amount: number): string {
  return Math.max(0, Math.round(amount)).toLocaleString("zh-CN");
}

export function skillTargetFor(character: CharacterForTarget): number {
  if (character.targetSkillMode === "custom") {
    return Math.max(0, Math.min(180, character.customSkillTarget));
  }
  return Math.min(character.targetLevel + 10, 150);
}

export const SKILL_GATE_REQUIRED_COUNT = 5;

/**
 * Before each level-up at character level L (20–120), at least five sect skills must
 * reach L - floor(L / 5) - 10. Reaching level 20 has no gate yet; the first checked
 * step is 20 → 21. This mirrors the Rust calculator: the requirement is evaluated at
 * the last constrained pre-upgrade level.
 */
export function skillGateRequiredLevel(currentLevel: number, targetLevel: number): number | null {
  if (currentLevel >= 120 || targetLevel <= currentLevel || targetLevel <= 20) return null;
  const firstPreUpgradeLevel = Math.max(currentLevel, 20);
  const lastPreUpgradeLevel = Math.min(targetLevel - 1, 120);
  if (firstPreUpgradeLevel > lastPreUpgradeLevel) return null;
  return lastPreUpgradeLevel - Math.floor(lastPreUpgradeLevel / 5) - 10;
}

type CharacterForTarget = {
  targetLevel: number;
  targetSkillMode: "auto" | "custom";
  customSkillTarget: number;
};

export function defaultTargetLevel(level: number): number {
  if (level < 55) return 69;
  return Math.min(level + 10, 175);
}

export function clamp(value: number, minimum: number, maximum: number): number {
  return Math.min(maximum, Math.max(minimum, value));
}

/** Convert an invalid controlled numeric field into a safe integer. */
export function parseWholeNumber(raw: string): number | null {
  if (!/^\d+$/.test(raw.trim())) return null;
  const parsed = Number(raw);
  return Number.isSafeInteger(parsed) ? parsed : null;
}

export function percent(part: number, whole: number): number {
  if (whole <= 0) return 100;
  return Math.min(100, Math.max(0, (part / whole) * 100));
}

export function formatDateTime(timestamp: number): string {
  if (!timestamp) return "—";
  return new Intl.DateTimeFormat("zh-CN", {
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  }).format(new Date(timestamp));
}

export function todayLabel(): string {
  return new Intl.DateTimeFormat("zh-CN", {
    year: "numeric",
    month: "long",
    day: "numeric",
    weekday: "long",
  }).format(new Date());
}
