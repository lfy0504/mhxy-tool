import fatianIcon from "./assets/skills/lingbo/fatian-xiangdi.png";
import jiuzhuanIcon from "./assets/skills/lingbo/jiuzhuan-xuangong.png";
import qitunIcon from "./assets/skills/lingbo/qitun-shanhe.png";
import tiandiIcon from "./assets/skills/lingbo/tiandi-wuji.png";
import wushenIcon from "./assets/skills/lingbo/wushen-xiansheng.png";
import xiaoaoIcon from "./assets/skills/lingbo/xiaoao.png";
import zhumoIcon from "./assets/skills/lingbo/zhumo.png";

export type SkillMeta = {
  /** Position in the game screenshot's visual reading order (OCR output). */
  slot: number;
  name: string;
  iconKey: string | null;
  /** 1 = upgrade first. */
  priority: number;
  isMain: boolean;
  focus: string;
  effect: string;
};

export const skillIcons: Record<string, string> = {
  "tiandi-wuji": tiandiIcon,
  "qitun-shanhe": qitunIcon,
  "fatian-xiangdi": fatianIcon,
  zhumo: zhumoIcon,
  xiaoao: xiaoaoIcon,
  "wushen-xiansheng": wushenIcon,
  "jiuzhuan-xuangong": jiuzhuanIcon,
};

/**
 * 凌波城 "日常成长 / 性价比" reference order.
 * Keep in sync with src-tauri/src/skills.rs.
 */
const LINGBO_SKILLS: SkillMeta[] = [
  {
    slot: 5,
    name: "天地无极",
    iconKey: "tiandi-wuji",
    priority: 1,
    isMain: true,
    focus: "主技能",
    effect: "主技能｜其他技能等级不能高于它；提高战意带来的伤害",
  },
  {
    slot: 4,
    name: "气吞山河",
    iconKey: "qitun-shanhe",
    priority: 2,
    isMain: false,
    focus: "核心输出",
    effect: "按等级提高伤害；含浪涌、翻江搅海等主攻法术",
  },
  {
    slot: 7,
    name: "法天象地",
    iconKey: "fatian-xiangdi",
    priority: 3,
    isMain: false,
    focus: "命中",
    effect: "按等级提高命中；含无穷妙道、纵地金光",
  },
  {
    slot: 6,
    name: "诛魔",
    iconKey: "zhumo",
    priority: 4,
    isMain: false,
    focus: "防御",
    effect: "按等级提高防御；含腾雷、指地成钢",
  },
  {
    slot: 3,
    name: "啸傲",
    iconKey: "xiaoao",
    priority: 5,
    isMain: false,
    focus: "灵力",
    effect: "提高灵力；穿云破空可制作临时符，按需提升",
  },
  {
    slot: 1,
    name: "武神显圣",
    iconKey: "wushen-xiansheng",
    priority: 6,
    isMain: false,
    focus: "辅助",
    effect: "碎星诀增伤、镇魂诀抗封；日常按需提升，优先级靠后",
  },
  {
    slot: 2,
    name: "九转玄功",
    iconKey: "jiuzhuan-xuangong",
    priority: 7,
    isMain: false,
    focus: "生存",
    effect: "不动如山减伤；偏生存与 PK，日常最后再补",
  },
];

/** Definitions sorted by guide priority; unknown sects fall back to neutral OCR-slot labels. */
export function getSkillCatalog(sect: string): SkillMeta[] {
  if (sect.includes("凌波")) return LINGBO_SKILLS;
  return Array.from({ length: 7 }, (_, index) => {
    const slot = index + 1;
    return {
      slot,
      name: `技能 ${slot}`,
      iconKey: null,
      priority: slot,
      isMain: false,
      focus: "通用",
      effect: "该门派的图标、名称和攻略顺序尚未内置，暂按截图读序显示",
    };
  });
}
