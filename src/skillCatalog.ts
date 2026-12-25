import fatianIcon from "./assets/skills/lingbo/fatian-xiangdi.png";
import jiuzhuanIcon from "./assets/skills/lingbo/jiuzhuan-xuangong.png";
import qitunIcon from "./assets/skills/lingbo/qitun-shanhe.png";
import tiandiIcon from "./assets/skills/lingbo/tiandi-wuji.png";
import wushenIcon from "./assets/skills/lingbo/wushen-xiansheng.png";
import xiaoaoIcon from "./assets/skills/lingbo/xiaoao.png";
import zhumoIcon from "./assets/skills/lingbo/zhumo.png";
import chenYuLuoYanIcon from "./assets/skills/nver/chen-yu-luo-yan.png";
import qingGuoQingChengIcon from "./assets/skills/nver/qing-guo-qing-cheng.png";
import biYueXiuHuaIcon from "./assets/skills/nver/bi-yue-xiu-hua.png";
import xiangPiaoLanSheIcon from "./assets/skills/nver/xiang-piao-lan-she.png";
import duJingIcon from "./assets/skills/nver/du-jing.png";
import yuZhiBingJiIcon from "./assets/skills/nver/yu-zhi-bing-ji.png";
import qingGeMiaoWuIcon from "./assets/skills/nver/qing-ge-miao-wu.png";
import juHunJueIcon from "./assets/skills/difu/ju-hun-jue.png";
import youMingShuIcon from "./assets/skills/difu/you-ming-shu.png";
import lingTongShuIcon from "./assets/skills/difu/ling-tong-shu.png";
import jiuYouYinHunIcon from "./assets/skills/difu/jiu-you-yin-hun.png";
import liuDaoLunHuiIcon from "./assets/skills/difu/liu-dao-lun-hui.png";
import shiFuEIcon from "./assets/skills/difu/shi-fu-e.png";
import wuChangBuIcon from "./assets/skills/difu/wu-chang-bu.png";
import songJingIcon from "./assets/skills/huasheng/song-jing.png";
import xiaoChengFoFaIcon from "./assets/skills/huasheng/xiao-cheng-fo-fa.png";
import foGuangPuZhaoIcon from "./assets/skills/huasheng/fo-guang-pu-zhao.png";
import daCiDaBeiIcon from "./assets/skills/huasheng/da-ci-da-bei.png";
import jinGangFuMoIcon from "./assets/skills/huasheng/jin-gang-fu-mo.png";
import qiHuangZhiShuIcon from "./assets/skills/huasheng/qi-huang-zhi-shu.png";
import duShiBuIcon from "./assets/skills/huasheng/du-shi-bu.png";
import huFengHuanYuIcon from "./assets/skills/longgong/hu-feng-huan-yu.png";
import jiuLongJueIcon from "./assets/skills/longgong/jiu-long-jue.png";
import longTengIcon from "./assets/skills/longgong/long-teng.png";
import niLinIcon from "./assets/skills/longgong/ni-lin.png";
import poLangJueIcon from "./assets/skills/longgong/po-lang-jue.png";
import youLongShuIcon from "./assets/skills/longgong/you-long-shu.png";
import longFuIcon from "./assets/skills/longgong/long-fu.png";
import type { SkillTier } from "./types";

export type SkillMeta = {
  /** Position in the game screenshot's visual reading order (OCR output). */
  slot: number;
  name: string;
  iconKey: string | null;
  /** 1 = upgrade first. */
  priority: number;
  isMain: boolean;
  /** Daily-value grouping shown as the 主要 / 次要 / 不必要 tag. */
  tier: SkillTier;
  focus: string;
  effect: string;
};

type SkillSeed = Omit<SkillMeta, "tier">;

export const skillIcons: Record<string, string> = {
  "tiandi-wuji": tiandiIcon,
  "qitun-shanhe": qitunIcon,
  "fatian-xiangdi": fatianIcon,
  zhumo: zhumoIcon,
  xiaoao: xiaoaoIcon,
  "wushen-xiansheng": wushenIcon,
  "jiuzhuan-xuangong": jiuzhuanIcon,
  "chen-yu-luo-yan": chenYuLuoYanIcon,
  "qing-guo-qing-cheng": qingGuoQingChengIcon,
  "bi-yue-xiu-hua": biYueXiuHuaIcon,
  "xiang-piao-lan-she": xiangPiaoLanSheIcon,
  "du-jing": duJingIcon,
  "yu-zhi-bing-ji": yuZhiBingJiIcon,
  "qing-ge-miao-wu": qingGeMiaoWuIcon,
  "ju-hun-jue": juHunJueIcon,
  "you-ming-shu": youMingShuIcon,
  "ling-tong-shu": lingTongShuIcon,
  "jiu-you-yin-hun": jiuYouYinHunIcon,
  "liu-dao-lun-hui": liuDaoLunHuiIcon,
  "shi-fu-e": shiFuEIcon,
  "wu-chang-bu": wuChangBuIcon,
  "song-jing": songJingIcon,
  "xiao-cheng-fo-fa": xiaoChengFoFaIcon,
  "fo-guang-pu-zhao": foGuangPuZhaoIcon,
  "da-ci-da-bei": daCiDaBeiIcon,
  "jin-gang-fu-mo": jinGangFuMoIcon,
  "qi-huang-zhi-shu": qiHuangZhiShuIcon,
  "du-shi-bu": duShiBuIcon,
  "hu-feng-huan-yu": huFengHuanYuIcon,
  "jiu-long-jue": jiuLongJueIcon,
  "long-teng": longTengIcon,
  "ni-lin": niLinIcon,
  "po-lang-jue": poLangJueIcon,
  "you-long-shu": youLongShuIcon,
  "long-fu": longFuIcon,
};

/**
 * 凌波城 "日常成长 / 性价比" reference order.
 * Keep in sync with src-tauri/src/skills.rs.
 */
const LINGBO_SKILLS: SkillSeed[] = [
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

/** 女儿村：日常固伤 / 封系性价比顺序。 */
const NVER_SKILLS: SkillSeed[] = [
  {
    slot: 5,
    name: "毒经",
    iconKey: "du-jing",
    priority: 1,
    isMain: true,
    focus: "主技能",
    effect: "主技能｜其他技能等级不能高于它；提高伤害，强化暗器与雨落寒沙",
  },
  {
    slot: 1,
    name: "沉鱼落雁",
    iconKey: "chen-yu-luo-yan",
    priority: 2,
    isMain: false,
    focus: "固伤核心",
    effect: "含满天花雨、情天恨海、雨落寒沙；日常固伤与群秒核心",
  },
  {
    slot: 3,
    name: "闭月羞花",
    iconKey: "bi-yue-xiu-hua",
    priority: 3,
    isMain: false,
    focus: "核心封印",
    effect: "含莲步轻舞、如花解语、似玉生香、娉婷嬝娜；核心封印",
  },
  {
    slot: 7,
    name: "清歌妙舞",
    iconKey: "qing-ge-miao-wu",
    priority: 4,
    isMain: false,
    focus: "速度",
    effect: "按等级提高速度；含移形换影、飞花摘叶",
  },
  {
    slot: 4,
    name: "香飘兰麝",
    iconKey: "xiang-piao-lan-she",
    priority: 5,
    isMain: false,
    focus: "灵力",
    effect: "按等级提高灵力；含轻如鸿毛",
  },
  {
    slot: 6,
    name: "玉质冰肌",
    iconKey: "yu-zhi-bing-ji",
    priority: 6,
    isMain: false,
    focus: "防御",
    effect: "按等级提高防御力；含百毒不侵",
  },
  {
    slot: 2,
    name: "倾国倾城",
    iconKey: "qing-guo-qing-cheng",
    priority: 7,
    isMain: false,
    focus: "封印控制",
    effect: "含红袖添香、楚楚可怜、一笑倾城；日常只补升级门槛",
  },
];

/** 阴曹地府：主技能灵通术；任务力地府的伤害、群秒与辅助技能优先。 */
const DIFU_SKILLS: SkillSeed[] = [
  {
    slot: 3,
    name: "灵通术",
    iconKey: "ling-tong-shu",
    priority: 1,
    isMain: true,
    focus: "主技能",
    effect: "主技能｜其他技能等级不能高于它；含堪察令、寡欲令",
  },
  {
    slot: 5,
    name: "六道轮回",
    iconKey: "liu-dao-lun-hui",
    priority: 2,
    isMain: false,
    focus: "核心伤害",
    effect: "按等级提高伤害力；含魂飞魄散，力地府优先补满",
  },
  {
    slot: 2,
    name: "幽冥术",
    iconKey: "you-ming-shu",
    priority: 3,
    isMain: false,
    focus: "群秒固伤",
    effect: "含阎罗令、锢魂术、黄泉之息；日常群秒/固伤核心",
  },
  {
    slot: 1,
    name: "拘魂诀",
    iconKey: "ju-hun-jue",
    priority: 4,
    isMain: false,
    focus: "辅助符术",
    effect: "含判官令、还阳术、尸气漫天；辅助与临时法防符",
  },
  {
    slot: 7,
    name: "无常步",
    iconKey: "wu-chang-bu",
    priority: 5,
    isMain: false,
    focus: "躲避",
    effect: "按等级提高躲避力；含杳无音讯，偏速度/功能",
  },
  {
    slot: 4,
    name: "九幽阴魂",
    iconKey: "jiu-you-yin-hun",
    priority: 6,
    isMain: false,
    focus: "灵力感知",
    effect: "按等级提高灵力；含幽冥鬼眼、冤魂不散，偏功能与 PK",
  },
  {
    slot: 6,
    name: "尸腐恶",
    iconKey: "shi-fu-e",
    priority: 7,
    isMain: false,
    focus: "防御",
    effect: "按等级提高防御力；含尸腐毒、修罗隐身，日常靠后",
  },
];

/** 化生寺：主技能小乘佛法；治疗与金刚增益优先，输出、回门技能靠后。 */
const HUASHENG_SKILLS: SkillSeed[] = [
  {
    slot: 2,
    name: "小乘佛法",
    iconKey: "xiao-cheng-fo-fa",
    priority: 1,
    isMain: true,
    focus: "主技能",
    effect: "主技能｜其他技能等级不能高于它；提高灵力与法防，含紫气东来",
  },
  {
    slot: 6,
    name: "岐黄之术",
    iconKey: "qi-huang-zhi-shu",
    priority: 2,
    isMain: false,
    focus: "核心治疗",
    effect: "含推气过宫、活血、妙手回春、救死扶伤、舍生取义；核心治疗",
  },
  {
    slot: 3,
    name: "佛光普照",
    iconKey: "fo-guang-pu-zhao",
    priority: 3,
    isMain: false,
    focus: "核心增益",
    effect: "含金刚护体、金刚护法、韦陀护法、一苇渡江、拈花妙指；核心增益",
  },
  {
    slot: 4,
    name: "大慈大悲",
    iconKey: "da-ci-da-bei",
    priority: 4,
    isMain: false,
    focus: "防御",
    effect: "按等级提高防御力；含我佛慈悲，兼顾救人",
  },
  {
    slot: 5,
    name: "金刚伏魔",
    iconKey: "jin-gang-fu-mo",
    priority: 5,
    isMain: false,
    focus: "伤害",
    effect: "按等级提高伤害力；含佛法无边，偏输出",
  },
  {
    slot: 1,
    name: "诵经",
    iconKey: "song-jing",
    priority: 6,
    isMain: false,
    focus: "群秒",
    effect: "含唧唧歪歪；日常法系群秒/补伤害",
  },
  {
    slot: 7,
    name: "渡世步",
    iconKey: "du-shi-bu",
    priority: 7,
    isMain: false,
    focus: "躲避",
    effect: "按等级提高躲避力；含佛门普渡，日常最后再补",
  },
];

/** 龙宫：主技能九龙诀；龙卷群秒、面板伤害与龙附临时伤害符优先。 */
const LONGGONG_SKILLS: SkillSeed[] = [
  {
    slot: 2,
    name: "九龙诀",
    iconKey: "jiu-long-jue",
    priority: 1,
    isMain: true,
    focus: "主技能",
    effect: "主技能｜其他技能等级不能高于它；提高灵力与法伤法防，含解封、清心、二龙戏珠",
  },
  {
    slot: 1,
    name: "呼风唤雨",
    iconKey: "hu-feng-huan-yu",
    priority: 2,
    isMain: false,
    focus: "核心群秒",
    effect: "含龙卷雨击；日常挂机核心群秒，等级越高伤害越高",
  },
  {
    slot: 5,
    name: "破浪诀",
    iconKey: "po-lang-jue",
    priority: 3,
    isMain: false,
    focus: "伤害",
    effect: "按等级提高伤害力；含神龙摆尾，伤害可转化为法伤",
  },
  {
    slot: 7,
    name: "龙附",
    iconKey: "long-fu",
    priority: 4,
    isMain: false,
    focus: "临时符",
    effect: "含龙吟、龙啸九天、龙附；制作武器临时伤害符，也可卖符回本",
  },
  {
    slot: 4,
    name: "逆鳞",
    iconKey: "ni-lin",
    priority: 5,
    isMain: false,
    focus: "防御",
    effect: "按等级提高防御力；含逆鳞，提升生存能力",
  },
  {
    slot: 3,
    name: "龙腾",
    iconKey: "long-teng",
    priority: 6,
    isMain: false,
    focus: "单秒",
    effect: "含龙腾单法；适合单点收尾或难度点杀",
  },
  {
    slot: 6,
    name: "游龙术",
    iconKey: "you-long-shu",
    priority: 7,
    isMain: false,
    focus: "躲避",
    effect: "按等级提高躲避力；含乘风破浪、水遁，偏功能与回门",
  },
];

export const skillTierLabels: Record<SkillTier, string> = {
  primary: "主要",
  secondary: "次要",
  unnecessary: "不必要",
  unknown: "通用",
};

/** Built-in sect choices; `match` keeps OCR / older aliases usable. */
export const SECT_OPTIONS = [
  { name: "凌波城", match: "凌波" },
  { name: "女儿村", match: "女儿" },
  { name: "阴曹地府", match: "地府" },
  { name: "化生寺", match: "化生" },
  { name: "龙宫", match: "龙宫" },
] as const;

export function normalizeSectName(raw: string): string {
  const trimmed = raw.trim();
  return SECT_OPTIONS.find((option) => trimmed.includes(option.match))?.name ?? trimmed;
}

/**
 * The initial plan maxes only the main skill plus the guide's core role skill
 * (priority 2: core output, or core healing for 化生寺). Other primary-tagged
 * utility skills stay at their current level.
 */
export function isStarterCoreSkill(skill: SkillMeta): boolean {
  return skill.isMain || (skill.tier === "primary" && skill.priority === 2);
}

type TierProfile = {
  matchKey: string;
  /** Priority 1..=primaryThrough is labelled 主要. */
  primaryThrough: number;
  /** Priority 1..=secondaryThrough is labelled 次要; later rows are 不必要. */
  secondaryThrough: number;
  skills: SkillSeed[];
};

const SECT_PROFILES: TierProfile[] = [
  {
    matchKey: "凌波",
    primaryThrough: 3,
    secondaryThrough: 5,
    skills: LINGBO_SKILLS,
  },
  {
    matchKey: "女儿",
    primaryThrough: 4,
    secondaryThrough: 6,
    skills: NVER_SKILLS,
  },
  {
    matchKey: "地府",
    primaryThrough: 3,
    secondaryThrough: 6,
    skills: DIFU_SKILLS,
  },
  {
    matchKey: "化生",
    primaryThrough: 3,
    secondaryThrough: 6,
    skills: HUASHENG_SKILLS,
  },
  {
    matchKey: "龙宫",
    primaryThrough: 3,
    secondaryThrough: 6,
    skills: LONGGONG_SKILLS,
  },
];

function tierFor(priority: number, profile: TierProfile): SkillTier {
  if (priority <= profile.primaryThrough) return "primary";
  if (priority <= profile.secondaryThrough) return "secondary";
  return "unnecessary";
}

/** Definitions sorted by guide priority; unknown sects fall back to neutral OCR-slot labels. */
export function getSkillCatalog(sect: string): SkillMeta[] {
  const profile = SECT_PROFILES.find((candidate) => sect.includes(candidate.matchKey));
  if (profile) {
    return profile.skills.map((skill) => ({ ...skill, tier: tierFor(skill.priority, profile) }));
  }
  return Array.from({ length: 7 }, (_, index) => {
    const slot = index + 1;
    return {
      slot,
      name: `技能 ${slot}`,
      iconKey: null,
      priority: slot,
      isMain: false,
      tier: "unknown",
      focus: "通用",
      effect: "该门派的图标、名称和攻略顺序尚未内置，暂按截图读序显示",
    };
  });
}
