import {
  ArrowRight,
  Check,
  CircleAlert,
  ClipboardPaste,
  Coins,
  Image as ImageIcon,
  Info,
  LoaderCircle,
  MapPin,
  Pencil,
  RefreshCw,
  Save,
  ShieldCheck,
  Sparkles,
  Swords,
  Target,
  UserRound,
  Wallet,
  Zap,
} from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import type { ReactNode } from "react";
import {
  clamp,
  compactAmount,
  exactNumber,
  parseWholeNumber,
  percent,
  SKILL_GATE_REQUIRED_COUNT,
  skillGateRequiredLevel,
  skillTargetFor,
} from "../lib/format";
import {
  getSkillCatalog,
  skillIcons,
  skillTierLabels,
} from "../skillCatalog";
import type {
  Character,
  OcrBusy,
  OcrKind,
  OcrStatusMap,
  UpgradePlan,
} from "../types";
import { Amount, compactText } from "./Amount";
import { TargetControl } from "./TargetControl";

type UpdateCharacter = (updater: (character: Character) => Character) => void;

type DashboardProps = {
  active: Character;
  plan: UpgradePlan | null;
  planError: string | null;
  planLoading: boolean;
  ocrStatus: OcrStatusMap;
  ocrBusy: OcrBusy | null;
  onUpdate: UpdateCharacter;
  onRecognize: (kind: OcrKind) => void;
  onPasteScreenshot: () => void;
  onEdit: () => void;
  onNotify: (message: string) => void;
  onSave: () => void;
  saving: boolean;
};

type CharacterPageProps = {
  active: Character | null;
  plan: UpgradePlan | null;
  planError: string | null;
  planLoading: boolean;
  ocrStatus: OcrStatusMap;
  ocrBusy: OcrBusy | null;
  onUpdate: UpdateCharacter;
  onRecognize: (kind: OcrKind) => void;
  onPasteScreenshot: () => void;
  onEdit: () => void;
  onNotify: (message: string) => void;
  onSave: () => void;
  saving: boolean;
  onAdd: () => void;
  onDemo: () => void;
};

export function CharacterPage(props: CharacterPageProps) {
  if (!props.active) {
    return (
      <EmptyCharacterPage
        onRecognize={props.onRecognize}
        onPasteScreenshot={props.onPasteScreenshot}
        onAdd={props.onAdd}
        onDemo={props.onDemo}
        ocrBusy={props.ocrBusy}
      />
    );
  }
  return <CharacterDashboard {...props} active={props.active} />;
}

function PageHeader({
  eyebrow,
  title,
  description,
  aside,
}: {
  eyebrow: string;
  title: string;
  description: string;
  aside?: ReactNode;
}) {
  return (
    <header className="page-header">
      <div>
        <div className="page-eyebrow">{eyebrow}</div>
        <h1>{title}</h1>
        <p>{description}</p>
      </div>
      {aside}
    </header>
  );
}

function ShortfallCard({
  tone,
  shortfall,
  owned,
  total,
  planReady,
}: {
  tone: "exp" | "reserve";
  shortfall: number;
  owned: number;
  total: number;
  planReady: boolean;
}) {
  const isExp = tone === "exp";
  const covered = planReady && shortfall === 0;
  const compact = compactAmount(shortfall);
  const coverage = planReady ? percent(owned, total) : 0;
  return (
    <article className={`shortfall-card tone-${tone} ${covered ? "is-covered" : ""}`}>
      <div className="shortfall-head">
        <div className="shortfall-icon">{isExp ? <Zap size={18} /> : <Coins size={18} />}</div>
        <div className="shortfall-heading">
          <span className="field-label">{isExp ? "经验还差" : "储备金还差"}</span>
          <p>
            {isExp
              ? "人物升级经验 + 七项师门技能经验"
              : "七项师门技能升到目标上限所需游戏币"}
          </p>
        </div>
        <span className={`status-chip ${covered ? "is-ok" : ""}`}>
          <i />
          {!planReady ? "计算中" : covered ? "已经备足" : "仍有缺口"}
        </span>
      </div>
      <div className="shortfall-summary">
        <div className="shortfall-number" aria-live="polite">
          {planReady ? (
            <>
              <span>{compact.value}</span>
              {compact.unit && <small>{compact.unit}</small>}
              <em>{isExp ? "点" : "两"}</em>
            </>
          ) : (
            <span className="calculating-number">···</span>
          )}
        </div>
        <div className="shortfall-exact">
          精确差额 <b>{exactNumber(shortfall)}</b> {isExp ? "点经验" : "两储备金"}
        </div>
      </div>
      <div className="coverage">
        <div className="coverage-head">
          <span>
            已有 <b>{compactText(owned)}</b>
          </span>
          <span>
            需要 <b>{compactText(total)}</b>
          </span>
        </div>
        <div className="progress-track">
          <span style={{ width: `${coverage}%` }} />
        </div>
        <div className="coverage-foot">
          <span>当前进度 {coverage.toFixed(coverage === 100 || coverage === 0 ? 0 : 1)}%</span>
          <span>{covered ? "无需额外准备" : isExp ? "经验以现有可用经验抵扣" : "只用储备金抵扣"}</span>
        </div>
      </div>
    </article>
  );
}

function CharacterDashboard({
  active,
  plan,
  planError,
  planLoading,
  ocrStatus,
  ocrBusy,
  onUpdate,
  onRecognize,
  onPasteScreenshot,
  onEdit,
  onNotify,
  onSave,
  saving,
}: DashboardProps) {
  const planReady = plan !== null;
  const initial = Array.from(active.name)[0] || "角";

  return (
    <div className="content">
      {planError && (
        <div className="inline-alert is-error" role="alert">
          <CircleAlert size={17} />
          <span>{planError}</span>
        </div>
      )}

      <div className="overview-row">
        <section className="hero-card" aria-label="人物信息">
        <div className="hero-pattern" aria-hidden="true" />
        <div className="hero-left">
          <div className="hero-kicker">
            <span>角色档案</span>
            <i>PROFILE</i>
          </div>
          <div className="hero-identity">
            <div className={`hero-avatar${active.avatar ? " has-avatar" : ""}`}>
              {active.avatar ? (
                <img src={active.avatar} alt={`${active.name || "角色"}的头像`} />
              ) : (
                <span>{initial}</span>
              )}
              <small>{active.level}</small>
            </div>
            <div className="hero-name-block">
              <h2>{active.name || "未命名角色"}</h2>
              <div className="hero-meta">
                <span>
                  <MapPin size={14} />
                  {active.sect || "待识别门派"}
                </span>
                <span className="hero-level">Lv.{active.level}</span>
                <button type="button" className="hero-edit" onClick={onEdit}>
                  <Pencil size={13} />
                  编辑资料
                </button>
                <button
                  type="button"
                  className="hero-save"
                  onClick={onSave}
                  disabled={saving}
                  aria-busy={saving}
                  title="立即保存当前账号的计算状态：等级、经验、资源、技能等级、人物目标和各技能目标"
                >
                  {saving ? (
                    <LoaderCircle size={13} className="spin" />
                  ) : (
                    <Save size={13} />
                  )}
                  {saving ? "保存中…" : "保存状态"}
                </button>
              </div>
            </div>
          </div>
          <div className="hero-assets">
            <div className="hero-asset">
              <span className="hero-asset-label">
                <Zap size={13} />
                现有经验
              </span>
              <Amount value={active.currentExp} className="hero-asset-amount" />
              <span className="hero-asset-exact">{exactNumber(active.currentExp)}</span>
            </div>
            <div className="hero-asset">
              <span className="hero-asset-label">
                <Coins size={13} />
                储备金
              </span>
              <Amount value={active.reserve} className="hero-asset-amount" />
              <span className="hero-asset-exact">{exactNumber(active.reserve)} 两</span>
            </div>
            <div className="hero-asset is-muted">
              <span className="hero-asset-label">
                <Wallet size={13} />
                存银 <i>不抵扣</i>
              </span>
              <Amount value={active.cash} className="hero-asset-amount" />
              <span className="hero-asset-exact">{exactNumber(active.cash)} 两</span>
            </div>
          </div>
        </div>
        <div className="hero-target-card">
          <TargetControl
            value={active.targetLevel}
            currentLevel={active.level}
            onChange={(targetLevel) => onUpdate((character) => ({ ...character, targetLevel }))}
          />
        </div>
        </section>

        <div className="shortfall-stack" aria-label="当前资源缺口">
          <ShortfallCard
            tone="exp"
            shortfall={plan?.expShortfall ?? 0}
            owned={plan?.expOwned ?? active.currentExp}
            total={plan?.totalExpNeeded ?? 0}
            planReady={planReady}
          />
          <ShortfallCard
            tone="reserve"
            shortfall={plan?.reserveShortfall ?? 0}
            owned={plan?.reserveOwned ?? active.reserve}
            total={plan?.skillReserveNeeded ?? 0}
            planReady={planReady}
          />
        </div>
      </div>

      <div className="detail-layout">
        <SkillsPanel
          active={active}
          plan={plan}
          planReady={planReady}
          onUpdate={onUpdate}
          onNotify={onNotify}
        />
        <aside className="detail-side" aria-label="截图识别与费用明细">
          <OcrImportPanel
            ocrStatus={ocrStatus}
            ocrBusy={ocrBusy}
            onRecognize={onRecognize}
            onPasteScreenshot={onPasteScreenshot}
          />
          <BillPanel active={active} plan={plan} planReady={planReady} loading={planLoading} />
        </aside>
      </div>
    </div>
  );
}

function SkillField({
  value,
  disabled,
  onChange,
  ariaLabel,
}: {
  value: number;
  disabled?: boolean;
  onChange: (value: number) => void;
  ariaLabel: string;
}) {
  const [draft, setDraft] = useState(String(value));
  useEffect(() => {
    setDraft(String(value));
  }, [value]);

  return (
    <input
      className="skill-input"
      inputMode="numeric"
      aria-label={ariaLabel}
      value={draft}
      disabled={disabled}
      onChange={(event) => {
        const digits = event.target.value.replace(/\D/g, "").slice(0, 3);
        setDraft(digits);
        const parsed = parseWholeNumber(digits);
        if (parsed !== null && parsed >= 0 && parsed <= 180) onChange(parsed);
      }}
      onBlur={() => setDraft(String(value))}
    />
  );
}

function SkillTargetField({
  value,
  onChange,
  ariaLabel,
}: {
  value: number;
  onChange: (value: number) => void;
  ariaLabel: string;
}) {
  const [draft, setDraft] = useState(String(value));
  useEffect(() => {
    setDraft(String(value));
  }, [value]);

  return (
    <input
      className="skill-target-edit-input"
      inputMode="numeric"
      aria-label={ariaLabel}
      value={draft}
      title="单独设置目标等级（0–180），主技能上限规则仍然生效"
      onChange={(event) => {
        const digits = event.target.value.replace(/\D/g, "").slice(0, 3);
        setDraft(digits);
        const parsed = parseWholeNumber(digits);
        if (parsed !== null && parsed <= 180) onChange(parsed);
      }}
      onBlur={() => setDraft(String(value))}
    />
  );
}

function SkillsPanel({
  active,
  plan,
  planReady,
  onUpdate,
  onNotify,
}: {
  active: Character;
  plan: UpgradePlan | null;
  planReady: boolean;
  onUpdate: UpdateCharacter;
  onNotify: (message: string) => void;
}) {
  const skillCatalog = useMemo(() => getSkillCatalog(active.sect), [active.sect]);
  const fallbackSkillTarget = skillTargetFor(active);
  const hasIndividualTargets = active.skillTargets?.length === 7;
  const isAuto = active.targetSkillMode === "auto" && !hasIndividualTargets;
  const requestedTargetFor = (slot: number) =>
    hasIndividualTargets
      ? clamp(active.skillTargets[slot - 1] ?? fallbackSkillTarget, 0, 180)
      : fallbackSkillTarget;
  const mainMeta = skillCatalog.find((skill) => skill.isMain) ?? null;
  const mainCurrent = mainMeta
    ? (active.skills.find((skill) => skill.slot === mainMeta.slot)?.level ?? 0)
    : 0;
  const mainTarget =
    plan?.mainSkillTarget ??
    (mainMeta ? Math.max(mainCurrent, requestedTargetFor(mainMeta.slot)) : null);
  const skillsBySlot = useMemo(
    () => new Map(plan?.skills.map((skill) => [skill.slot, skill]) ?? []),
    [plan],
  );
  const starterGateLevel = skillGateRequiredLevel(active.level, active.targetLevel);

  const updateSkill = (slot: number, level: number) => {
    const meta = skillCatalog.find((skill) => skill.slot === slot);
    if (meta && mainMeta && mainTarget !== null && !meta.isMain && level > mainTarget) {
      onNotify(
        `「${meta.name}」当前等级 ${level} 级超过主技能「${mainMeta.name}」的 ${mainTarget} 级；主技能会自动补到 ${level} 级。`,
      );
    }
    onUpdate((character) => ({
      ...character,
      skills: character.skills.map((skill) =>
        skill.slot === slot ? { ...skill, level } : skill,
      ),
    }));
  };

  const updateSkillTarget = (slot: number, next: number) => {
    const meta = skillCatalog.find((skill) => skill.slot === slot);
    if (meta && mainMeta && mainTarget !== null && !meta.isMain && next > mainTarget) {
      onNotify(
        `「${meta.name}」目标 ${next} 级超过主技能「${mainMeta.name}」的 ${mainTarget} 级；其他技能不能高于主技能，实际目标按 ${mainTarget} 级计算。`,
      );
    }
    onUpdate((character) => {
      const sharedTarget = skillTargetFor(character);
      const targets = Array.from({ length: 7 }, (_, index) =>
        character.skillTargets?.length === 7
          ? (character.skillTargets[index] ?? sharedTarget)
          : sharedTarget,
      );
      targets[slot - 1] = clamp(next, 0, 180);
      return { ...character, targetSkillMode: "custom", skillTargets: targets };
    });
  };

  const applyStarterPlan = () => {
    onUpdate((character) => {
      const currentLevels = Array.from({ length: 7 }, (_, index) =>
        character.skills.find((skill) => skill.slot === index + 1)?.level ?? 0,
      );
      const nextTargets = [...currentLevels];
      const gateLevel = skillGateRequiredLevel(character.level, character.targetLevel);
      if (gateLevel !== null) {
        const highestCurrent = Math.max(...currentLevels);
        const mainIndex = skillCatalog.findIndex((skill) => skill.isMain);
        const mainLimit = () =>
          mainIndex >= 0 ? Math.max(nextTargets[mainIndex], highestCurrent) : 180;
        const effectiveTarget = (slot: number, isMain: boolean) => {
          const index = slot - 1;
          const current = currentLevels[index] ?? 0;
          const requested = nextTargets[index] ?? 0;
          if (isMain) return Math.max(current, requested, highestCurrent);
          return Math.max(current, Math.min(requested, mainLimit()));
        };
        const qualified = () =>
          skillCatalog.filter((skill) => effectiveTarget(skill.slot, skill.isMain) >= gateLevel)
            .length;

        // Keep skills already at or above the gate and raise only the minimum number of
        // missing skills in guide order (main skill first, so the cap never hides a pass).
        for (const meta of skillCatalog) {
          if (qualified() >= SKILL_GATE_REQUIRED_COUNT) break;
          if (effectiveTarget(meta.slot, meta.isMain) >= gateLevel) continue;
          nextTargets[meta.slot - 1] = Math.max(
            currentLevels[meta.slot - 1] ?? 0,
            gateLevel,
          );
        }
      }
      return {
        ...character,
        targetSkillMode: "custom",
        customSkillTarget: gateLevel ?? 0,
        skillTargets: nextTargets,
      };
    });
  };

  return (
    <section className="panel skills-panel">
      <div className="panel-heading skills-heading">
        <div>
          <div className="section-eyebrow">SECT SKILLS</div>
          <h2>师门技能</h2>
        </div>
        <div className="skills-target-tools">
          <button
            type="button"
            className={`skills-follow-button ${isAuto ? "is-active" : ""}`}
            onClick={() =>
              onUpdate((character) => ({
                ...character,
                targetSkillMode: "auto",
                skillTargets: [],
              }))
            }
            aria-pressed={isAuto}
            title="最高目标：技能目标 = 人物目标等级 + 10，封顶 150；点此清空单独目标"
          >
            <RefreshCw size={12} />
            最高目标
          </button>
          <button
            type="button"
            className="skills-starter-button"
            onClick={applyStarterPlan}
            title={
              starterGateLevel !== null
                ? `最低要求：保留当前人物目标 ${active.targetLevel} 级；只补足至少 5 项技能达到 ${starterGateLevel} 级升级门槛，已达标技能保持当前等级，不再拉满主技能和核心技能，之后可手动调整。`
                : `最低要求：保留当前人物目标 ${active.targetLevel} 级；当前等级段无需技能升级门槛，所有技能目标恢复为当前等级，之后可手动调整。`
            }
          >
            <Sparkles size={12} />
            最低要求
          </button>
        </div>
      </div>

      <div className="skills-toolbar">
        <p>
          {mainMeta ? (
            <>
              按攻略优先级排列；<strong>{mainMeta.name}</strong> 是主技能，其他技能不能高于它。
            </>
          ) : (
            <>当前门派尚未内置图标与攻略，按截图读序显示。</>
          )}
        </p>
        <span className="skills-edit-hint">等级与目标可直接改</span>
      </div>

      {plan?.skillGate && (
        <div
          className={`skill-cap-note skill-gate-note ${
            plan.skillGate.met ? "" : "is-warning"
          }`}
          role={plan.skillGate.met ? undefined : "status"}
        >
          {plan.skillGate.met ? <ShieldCheck size={14} /> : <CircleAlert size={14} />}
          <span>
            {plan.skillGate.met ? (
              <>
                升级门槛已满足：升至 {plan.skillGate.throughLevel} 级前，需要至少{" "}
                {plan.skillGate.requiredCount} 项师门技能达到{" "}
                <b>{plan.skillGate.requiredLevel}</b> 级；当前方案{" "}
                <b>{plan.skillGate.qualifiedCount}</b> 项达标。
              </>
            ) : (
              <>
                升级门槛未满足：升至 {plan.skillGate.throughLevel} 级前，至少{" "}
                {plan.skillGate.requiredCount} 项师门技能需要达到{" "}
                <b>{plan.skillGate.requiredLevel}</b> 级；当前方案只有{" "}
                <b>{plan.skillGate.qualifiedCount}</b> 项达标，还差{" "}
                <b>{plan.skillGate.requiredCount - plan.skillGate.qualifiedCount}</b>{" "}
                项。请至少把{" "}
                {plan.skillGate.requiredCount - plan.skillGate.qualifiedCount} 项技能目标提高到{" "}
                {plan.skillGate.requiredLevel} 级。
              </>
            )}
          </span>
        </div>
      )}

      <div className="skills-grid">
        {skillCatalog.map((meta) => {
          const characterSkill = active.skills.find((skill) => skill.slot === meta.slot) ?? {
            slot: meta.slot,
            level: 0,
          };
          const skillPlan = skillsBySlot.get(meta.slot);
          const achieved = planReady && skillPlan && skillPlan.levelsGained === 0;
          const iconSrc = meta.iconKey ? skillIcons[meta.iconKey] : undefined;
          const tierLabel = skillTierLabels[meta.tier];
          const requestedTarget = requestedTargetFor(meta.slot);
          const fallbackTarget =
            meta.isMain && mainTarget !== null ? mainTarget : requestedTarget;
          const effectiveTarget = skillPlan?.effectiveTarget ?? fallbackTarget;
          const capped = requestedTarget > effectiveTarget;
          return (
            <div
              key={meta.slot}
              className={`skill-tile tier-${meta.tier} ${meta.isMain ? "is-main" : ""} ${
                achieved ? "is-achieved" : ""
              }`}
              title={`${tierLabel}技能｜攻略优先级 ${meta.priority}｜${meta.name}：${meta.effect}${
                capped ? `；受主技能上限约束，当前实际目标为 ${effectiveTarget} 级` : ""
              }`}
            >
              <div className="skill-tile-top">
                <span className="skill-rank">{String(meta.priority).padStart(2, "0")}</span>
                {meta.tier !== "unknown" && (
                  <span className={`tier-tag is-${meta.tier}`}>{tierLabel}</span>
                )}
              </div>
              <div className="skill-identity">
                {iconSrc ? (
                  <img
                    className="skill-icon"
                    src={iconSrc}
                    alt={`${meta.name}图标`}
                    draggable={false}
                  />
                ) : (
                  <span className="skill-icon-fallback">
                    {String(meta.slot).padStart(2, "0")}
                  </span>
                )}
                <div className="skill-name-wrap">
                  <span className="skill-name">{meta.name}</span>
                  <span className="skill-role">{meta.focus}</span>
                </div>
              </div>
              <div className="skill-levels">
                <label className="skill-level-block">
                  <span className="skill-level-caption">当前等级</span>
                  <SkillField
                    value={characterSkill.level}
                    onChange={(level) => updateSkill(meta.slot, level)}
                    ariaLabel={`${meta.name}当前等级`}
                  />
                </label>
                <span className="skill-level-arrow" aria-hidden="true">
                  →
                </span>
                <label
                  className={`skill-level-block skill-level-goal ${capped ? "is-capped" : ""}`}
                  title={
                    capped
                      ? `已设置目标 ${requestedTarget} 级，但其他技能不能高于主技能，当前实际目标为 ${effectiveTarget} 级`
                      : `单独设置${meta.name}的目标等级`
                  }
                >
                  <span className="skill-level-caption">目标等级</span>
                  <SkillTargetField
                    value={requestedTarget}
                    onChange={(target) => updateSkillTarget(meta.slot, target)}
                    ariaLabel={`${meta.name}目标等级`}
                  />
                </label>
              </div>
              <div className={`skill-progress ${achieved ? "is-done" : ""}`}>
                {achieved ? (
                  <span className="skill-progress-done">
                    <Check size={11} />
                    已达成
                  </span>
                ) : (
                  <span className="skill-progress-todo">
                    还需提升 <b>{skillPlan?.levelsGained ?? "…"}</b> 级
                  </span>
                )}
              </div>
            </div>
          );
        })}
      </div>

      <div className="skills-summary">
        <div>
          <span>七项技能合计</span>
          <strong>
            {plan ? compactText(plan.skillExpNeeded) : "…"} <small>经验</small>
          </strong>
        </div>
        <i />
        <div>
          <span>技能储备金</span>
          <strong>
            {plan ? compactText(plan.skillReserveNeeded) : "…"} <small>两</small>
          </strong>
        </div>
        <p>
          <Info size={13} />
          按日常性价比分层：主要＝优先投入，次要＝按需补，不必要＝资源充足或特殊玩法再补。
        </p>
      </div>
    </section>
  );
}

type ImportCardDefinition = {
  kind: OcrKind;
  title: string;
  caption: string;
  tone: "red" | "gold" | "jade";
  icon: typeof UserRound;
};

const importCards: ImportCardDefinition[] = [
  {
    kind: "character",
    title: "人物状态",
    caption: "角色名称 · 门派 · 等级 · 升级经验 · 获得经验",
    tone: "red",
    icon: UserRound,
  },
  {
    kind: "skills",
    title: "师门技能",
    caption: "主技能面板里的 7 项技能等级",
    tone: "gold",
    icon: Swords,
  },
  {
    kind: "bag",
    title: "道具行囊",
    caption: "储备金 · 存银（只把储备金计入抵扣）",
    tone: "jade",
    icon: Wallet,
  },
];

function OcrImportPanel({
  ocrStatus,
  ocrBusy,
  onRecognize,
  onPasteScreenshot,
}: {
  ocrStatus: OcrStatusMap;
  ocrBusy: OcrBusy | null;
  onRecognize: (kind: OcrKind) => void;
  onPasteScreenshot: () => void;
}) {
  const busyCard =
    ocrBusy && ocrBusy !== "clipboard"
      ? importCards.find((card) => card.kind === ocrBusy)
      : null;
  const failedCard = importCards.find((card) => ocrStatus[card.kind].state === "error");
  const errorText = failedCard
    ? ocrStatus[failedCard.kind].error || `${failedCard.title}识别失败，请重试。`
    : null;
  const doneTitles = importCards
    .filter((card) => ocrStatus[card.kind].state === "done")
    .map((card) => card.title);
  const busyText = ocrBusy
    ? ocrBusy === "clipboard"
      ? "正在识别剪贴板截图…"
      : `正在识别${busyCard?.title ?? "截图"}…`
    : null;
  const statusText =
    busyText ??
    errorText ??
    (doneTitles.length > 0
      ? `已填入：${doneTitles.join("、")}`
      : "Ctrl+V 粘贴完整截图 · 仅本机识别");

  return (
    <section className="panel ocr-panel" aria-label="截图识别">
      <div className="ocr-heading">
        <div>
          <div className="section-eyebrow">SCREENSHOT IMPORT</div>
          <h2>截图识别</h2>
        </div>
        <button
          type="button"
          className="ocr-paste-button"
          onClick={onPasteScreenshot}
          disabled={ocrBusy !== null}
          aria-busy={ocrBusy === "clipboard"}
          title="粘贴剪贴板里的完整游戏窗口截图（Ctrl+V），会自动判断截图类型"
        >
          {ocrBusy === "clipboard" ? (
            <LoaderCircle size={14} className="spin" />
          ) : (
            <ClipboardPaste size={14} />
          )}
          {ocrBusy === "clipboard" ? "识别中…" : "粘贴截图"}
        </button>
      </div>
      <div className="ocr-quick-grid" role="group" aria-label="按截图类型选择">
        {importCards.map((card) => {
          const Icon = card.icon;
          const status = ocrStatus[card.kind];
          const working = ocrBusy === card.kind || status.state === "working";
          const state = working ? "working" : status.state;
          return (
            <button
              key={card.kind}
              type="button"
              className={`ocr-quick tone-${card.tone} is-${state}`}
              onClick={() => onRecognize(card.kind)}
              disabled={ocrBusy !== null}
              aria-busy={working}
              title={`${card.title}：${card.caption}${status.fileName ? `（${status.fileName}）` : ""}${
                status.error
                  ? `；${status.error}`
                  : status.detail
                    ? `；${status.detail}`
                    : ""
              }`}
            >
              <span className="ocr-quick-icon">
                {working ? (
                  <LoaderCircle size={15} className="spin" />
                ) : (
                  <Icon size={15} strokeWidth={1.9} />
                )}
              </span>
              <span className="ocr-quick-text">
                <b>{card.title}</b>
                <small>
                  {working
                    ? "识别中…"
                    : status.state === "done"
                      ? "已填入"
                      : status.state === "error"
                        ? "失败，重试"
                        : "选择截图"}
                </small>
              </span>
            </button>
          );
        })}
      </div>
      <div
        className={`ocr-compact-status ${errorText ? "is-error" : ""} ${
          busyText ? "is-busy" : ""
        } ${doneTitles.length > 0 && !errorText && !busyText ? "is-done" : ""}`}
        role={errorText ? "alert" : undefined}
      >
        {errorText ? (
          <CircleAlert size={12} />
        ) : busyText ? (
          <LoaderCircle size={12} className="spin" />
        ) : (
          <ShieldCheck size={12} />
        )}
        <span>{statusText}</span>
      </div>
    </section>
  );
}

function BillPanel({
  active,
  plan,
  planReady,
  loading,
}: {
  active: Character;
  plan: UpgradePlan | null;
  planReady: boolean;
  loading: boolean;
}) {
  return (
    <section className="panel bill-panel">
      <div className="bill-heading">
        <div>
          <div className="section-eyebrow">UPGRADE BILL</div>
          <h2>升级账单</h2>
        </div>
        <span className="route-chip">
          Lv.{active.level}
          <ArrowRight size={13} />
          Lv.{active.targetLevel}
        </span>
      </div>
      {!planReady || !plan ? (
        <div className="bill-loading">
          <LoaderCircle size={19} className={loading ? "spin" : ""} />
          <span>正在核算升级成本…</span>
        </div>
      ) : (
        <>
          <div className="bill-ledger">
            <section className="bill-ledger-column tone-exp">
              <div className="bill-group-title">
                <Zap size={13} />
                经验账单
              </div>
              <BillRow label="人物升级" value={plan.characterExpNeeded} />
              <BillRow label="七项技能" value={plan.skillExpNeeded} />
              <BillRow label="所需合计" value={plan.totalExpNeeded} strong divider />
              <BillRow label="已有经验" value={plan.expOwned} muted minus />
              <BillResult
                label={plan.expShortfall > 0 ? "经验还差" : "经验已备足"}
                value={plan.expShortfall}
                tone="exp"
                ok={plan.expShortfall === 0}
              />
            </section>
            <section className="bill-ledger-column tone-reserve">
              <div className="bill-group-title">
                <Coins size={13} />
                储备金账单
              </div>
              <BillRow label="技能升级" value={plan.skillReserveNeeded} />
              <BillRow label="已有储备金" value={plan.reserveOwned} muted minus />
              <BillResult
                label={plan.reserveShortfall > 0 ? "储备金还差" : "储备金已备足"}
                value={plan.reserveShortfall}
                tone="reserve"
                ok={plan.reserveShortfall === 0}
              />
            </section>
          </div>
          <div className="bill-memory-note">
            <ShieldCheck size={12} />
            <span>
              只用储备金抵扣；存银 {compactText(active.cash)} 两仅展示，不参与计算。
            </span>
          </div>
        </>
      )}
    </section>
  );
}

function BillRow({
  label,
  value,
  strong,
  muted,
  divider,
  minus,
}: {
  label: string;
  value: number;
  strong?: boolean;
  muted?: boolean;
  divider?: boolean;
  minus?: boolean;
}) {
  return (
    <div
      className={`bill-row ${strong ? "is-strong" : ""} ${muted ? "is-muted" : ""} ${
        divider ? "has-divider" : ""
      }`}
    >
      <span>{label}</span>
      <b>
        {minus && <i>−</i>}
        {exactNumber(value)}
      </b>
    </div>
  );
}

function BillResult({
  label,
  value,
  tone,
  ok,
}: {
  label: string;
  value: number;
  tone: "exp" | "reserve";
  ok: boolean;
}) {
  const compact = compactAmount(value);
  return (
    <div
      className={`bill-result tone-${tone} ${ok ? "is-ok" : ""}`}
      title={`精确值 ${exactNumber(value)}`}
    >
      <span>{label}</span>
      <b>
        {ok ? (
          <>
            <Check size={15} /> 0
          </>
        ) : (
          <>
            <span>{compact.value}</span>
            {compact.unit && <small>{compact.unit}</small>}
          </>
        )}
      </b>
    </div>
  );
}

function EmptyCharacterPage({
  onRecognize,
  onPasteScreenshot,
  onAdd,
  onDemo,
  ocrBusy,
}: {
  onRecognize: (kind: OcrKind) => void;
  onPasteScreenshot: () => void;
  onAdd: () => void;
  onDemo: () => void;
  ocrBusy: OcrBusy | null;
}) {
  return (
    <div className="content empty-content">
      <PageHeader
        eyebrow="角色成长 / GET STARTED"
        title="把面板上的数字，变成下一级的路线。"
        description="不用再翻计算器、对着一堆数字手算。选一张或粘贴一张人物状态截图，剩下的交给账本。"
        aside={
          <div className="header-chip">
            <span className="live-dot" />
            Windows 本地识图
          </div>
        }
      />

      <section className="empty-stage">
        <div className="empty-copy">
          <div className="empty-kicker">
            <Sparkles size={15} />
            FIRST STEP
          </div>
          <h2>
            先导入一张
            <br />
            <em>人物状态</em>截图。
          </h2>
          <p>
            选择或粘贴截图，读出名称、门派、等级与经验，自动创建第一位角色。之后再用师门技能、道具行囊截图补齐技能等级和储备金。
          </p>
          <div className="empty-actions">
            <button
              type="button"
              className="button button-primary"
              onClick={() => onRecognize("character")}
              disabled={ocrBusy !== null}
            >
              {ocrBusy === "character" ? (
                <LoaderCircle size={18} className="spin" />
              ) : (
                <ImageIcon size={18} />
              )}
              选择人物状态截图
              <ArrowRight size={17} />
            </button>
            <button
              type="button"
              className="button button-secondary"
              onClick={onPasteScreenshot}
              disabled={ocrBusy !== null}
              aria-busy={ocrBusy === "clipboard"}
            >
              {ocrBusy === "clipboard" ? (
                <LoaderCircle size={16} className="spin" />
              ) : (
                <ClipboardPaste size={16} />
              )}
              {ocrBusy === "clipboard" ? "正在识别剪贴板…" : "粘贴截图"}
            </button>
            <button type="button" className="button button-secondary" onClick={onAdd}>
              <Pencil size={16} />
              手动新建空白角色
            </button>
          </div>
          <button type="button" className="demo-link" onClick={onDemo} disabled={ocrBusy !== null}>
            <Sparkles size={14} />
            先载入截图里的示例角色看看
            <ArrowRight size={13} />
          </button>
        </div>

        <div className="empty-visual" aria-hidden="true">
          <div className="visual-orbit orbit-one" />
          <div className="visual-orbit orbit-two" />
          <div className="visual-card">
            <div className="visual-top">
              <div className="visual-avatar">梦</div>
              <div className="visual-name">
                <span className="visual-line long" />
                <span className="visual-line short" />
              </div>
              <span className="visual-level">Lv.—</span>
            </div>
            <div className="visual-divider" />
            <div className="visual-metrics">
              <div>
                <span>经验缺口</span>
                <b>自动计算</b>
              </div>
              <div>
                <span>储备金缺口</span>
                <b>自动计算</b>
              </div>
            </div>
            <div className="visual-steps">
              <span>
                <i>01</i>人物状态
              </span>
              <ArrowRight size={12} />
              <span>
                <i>02</i>七项技能
              </span>
              <ArrowRight size={12} />
              <span>
                <i>03</i>目标规划
              </span>
            </div>
          </div>
          <div className="floating-tag tag-experience">
            <Zap size={14} />
            经验 · 实时算
          </div>
          <div className="floating-tag tag-reserve">
            <Coins size={14} />
            储备金 · 有依据
          </div>
        </div>
      </section>

      <section className="empty-steps" aria-label="使用步骤">
        <article>
          <span className="step-number">01</span>
          <div className="step-icon tone-red">
            <UserRound size={20} />
          </div>
          <h3>导入人物状态</h3>
          <p>识别名称、门派、等级、升级经验与当前获得的经验，第一张截图就能建好角色档案。</p>
        </article>
        <article>
          <span className="step-number">02</span>
          <div className="step-icon tone-jade">
            <Swords size={20} />
          </div>
          <h3>补齐技能与储备金</h3>
          <p>第二张截图给出七项师门技能等级，第三张截图读出储备金与存银，各字段都可手动校正。</p>
        </article>
        <article>
          <span className="step-number">03</span>
          <div className="step-icon tone-gold">
            <Target size={20} />
          </div>
          <h3>设一个目标等级</h3>
          <p>实时看到所需经验与储备金总和、现有资源，以及还差多少；角色可以随时添加、切换与分别保存。</p>
        </article>
      </section>
    </div>
  );
}
