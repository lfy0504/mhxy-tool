export type SkillTargetMode = "auto" | "custom";

export type SkillLevel = {
  slot: number;
  level: number;
};

export type Character = {
  id: string;
  name: string;
  nameManuallyEdited: boolean;
  sect: string;
  level: number;
  upgradeExp: number;
  currentExp: number;
  reserve: number;
  cash: number;
  skills: SkillLevel[];
  targetLevel: number;
  targetSkillMode: SkillTargetMode;
  customSkillTarget: number;
  /** Optional per-skill targets in visual-slot order; empty means use the shared skill target. */
  skillTargets: number[];
  /** PNG data URL of the portrait extracted from the 道具行囊 screenshot; empty shows initials. */
  avatar: string;
  createdAt: number;
  updatedAt: number;
};

export type AppData = {
  version: number;
  selectedId: string | null;
  characters: Character[];
  items: unknown[];
  earnings: unknown[];
};

export type SkillTier = "primary" | "secondary" | "unnecessary" | "unknown";

export type SkillPlan = {
  slot: number;
  name: string;
  iconKey: string | null;
  priority: number;
  isMain: boolean;
  tier: SkillTier;
  focus: string;
  effect: string;
  currentLevel: number;
  requestedTarget: number;
  effectiveTarget: number;
  levelsGained: number;
  expNeeded: number;
  reserveNeeded: number;
};

export type SkillGate = {
  throughLevel: number;
  requiredLevel: number;
  requiredCount: number;
  qualifiedCount: number;
  met: boolean;
};

export type UpgradePlan = {
  targetLevel: number;
  currentLevel: number;
  skillTarget: number;
  skillTargetAuto: boolean;
  mainSkillTarget: number | null;
  skillGate: SkillGate | null;
  characterExpNeeded: number;
  skillExpNeeded: number;
  totalExpNeeded: number;
  expOwned: number;
  expShortfall: number;
  expSurplus: number;
  skillReserveNeeded: number;
  reserveOwned: number;
  reserveShortfall: number;
  reserveSurplus: number;
  skills: SkillPlan[];
};

export type OcrKind = "character" | "skills" | "bag";
/** `clipboard` means the kind is still being detected from the pasted image. */
export type OcrBusy = OcrKind | "clipboard";
export type OcrCardStatus = {
  state: "idle" | "working" | "done" | "error";
  fileName?: string;
  detail?: string;
  error?: string;
};
export type OcrStatusMap = Record<OcrKind, OcrCardStatus>;
export type OcrRecognition =
  | {
      kind: "character";
      name: string;
      sect: string;
      level: number;
      upgradeExp: number;
      currentExp: number;
      warnings: string[];
    }
  | {
      kind: "skills";
      levels: SkillLevel[];
      warnings: string[];
    }
  | {
      kind: "bag";
      reserve: number;
      cash: number;
      avatar: string | null;
      warnings: string[];
    };

export type PageKey = "growth" | "items" | "earnings";
