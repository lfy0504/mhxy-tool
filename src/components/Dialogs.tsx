import { ChevronDown, CircleAlert, Save, Trash2, X } from "lucide-react";
import { useEffect, useState } from "react";
import { defaultTargetLevel, parseWholeNumber } from "../lib/format";
import { normalizeSectName, SECT_OPTIONS } from "../skillCatalog";
import type { Character } from "../types";

function useEscape(onClose: () => void) {
  useEffect(() => {
    const handleKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", handleKey);
    return () => window.removeEventListener("keydown", handleKey);
  }, [onClose]);
}

export function EditCharacterDialog({
  character,
  onClose,
  onSave,
}: {
  character: Character;
  onClose: () => void;
  onSave: (character: Character) => void;
}) {
  useEscape(onClose);
  const [name, setName] = useState(character.name);
  const [nameManuallyEdited, setNameManuallyEdited] = useState(
    character.nameManuallyEdited,
  );
  const [sect, setSect] = useState(() => normalizeSectName(character.sect));
  const [level, setLevel] = useState(String(character.level));
  const [upgradeExp, setUpgradeExp] = useState(String(character.upgradeExp));
  const [currentExp, setCurrentExp] = useState(String(character.currentExp));
  const [reserve, setReserve] = useState(String(character.reserve));
  const [cash, setCash] = useState(String(character.cash));
  const [error, setError] = useState<string | null>(null);
  const sectIsKnown = SECT_OPTIONS.some((option) => option.name === sect);

  const onlyDigits = (value: string, setter: (value: string) => void) => {
    setter(value.replace(/\D/g, "").slice(0, 12));
  };

  const handleSubmit = (event: React.FormEvent) => {
    event.preventDefault();
    const trimmedName = name.trim();
    const trimmedSect = sect.trim();
    if (!trimmedName) {
      setError("请填写角色名称");
      return;
    }
    if (!trimmedSect) {
      setError("请选择门派");
      return;
    }
    const parsedLevel = parseWholeNumber(level);
    if (parsedLevel === null || parsedLevel < 1 || parsedLevel > 175) {
      setError("等级需为 1–175 的整数");
      return;
    }
    const parsedUpgradeExp = parseWholeNumber(upgradeExp);
    const parsedCurrentExp = parseWholeNumber(currentExp);
    const parsedReserve = parseWholeNumber(reserve);
    const parsedCash = parseWholeNumber(cash);
    if (
      parsedUpgradeExp === null ||
      parsedCurrentExp === null ||
      parsedReserve === null ||
      parsedCash === null
    ) {
      setError("经验与金额需要填写非负整数");
      return;
    }
    const targetLevel =
      parsedLevel > character.targetLevel ? defaultTargetLevel(parsedLevel) : character.targetLevel;
    // Per-skill targets are bound to the old sect's skill slots. When the sect changes,
    // clear them so the new sect starts from the normal follow-level target.
    const sectChanged = normalizeSectName(character.sect) !== trimmedSect;
    onSave({
      ...character,
      name: trimmedName,
      nameManuallyEdited,
      sect: trimmedSect,
      level: parsedLevel,
      upgradeExp: parsedUpgradeExp,
      currentExp: parsedCurrentExp,
      reserve: parsedReserve,
      cash: parsedCash,
      targetLevel,
      targetSkillMode: sectChanged ? "auto" : character.targetSkillMode,
      skillTargets: sectChanged ? [] : character.skillTargets,
    });
  };

  return (
    <div
      className="modal-backdrop"
      role="presentation"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div className="modal edit-modal" role="dialog" aria-modal="true" aria-labelledby="edit-title">
        <div className="modal-heading">
          <div>
            <span>EDIT PROFILE</span>
            <h2 id="edit-title">编辑角色资料</h2>
          </div>
          <button type="button" className="icon-button" onClick={onClose} aria-label="关闭">
            <X size={18} />
          </button>
        </div>
        <form onSubmit={handleSubmit}>
          <div className="form-grid two-columns">
            <label className="form-field">
              <span>角色名称</span>
              <input
                autoFocus
                value={name}
                maxLength={24}
                onChange={(event) => {
                  setName(event.target.value);
                  setNameManuallyEdited(true);
                }}
              />
            </label>
            <label className="form-field">
              <span>门派</span>
              <div className="select-control">
                <select
                  aria-label="门派"
                  value={sect}
                  onChange={(event) => setSect(event.target.value)}
                >
                  <option value="" disabled>
                    请选择门派
                  </option>
                  {SECT_OPTIONS.map((option) => (
                    <option key={option.name} value={option.name}>
                      {option.name}
                    </option>
                  ))}
                  {!sectIsKnown && sect !== "" && (
                    <option value={sect}>{sect}（未内置）</option>
                  )}
                </select>
                <ChevronDown size={15} aria-hidden="true" />
              </div>
            </label>
          </div>
          <label
            className="name-lock-toggle"
            title="勾选后，识别人物状态截图时不会用 OCR 结果覆盖角色名。手动修改名称会自动勾选，取消勾选可允许 OCR 更新角色名。"
          >
            <input
              type="checkbox"
              checked={nameManuallyEdited}
              onChange={(event) => setNameManuallyEdited(event.target.checked)}
            />
            <span>锁定手动角色名，不让截图识别覆盖</span>
          </label>
          <div className="form-grid three-columns">
            <label className="form-field">
              <span>当前等级</span>
              <div className="input-with-suffix">
                <input
                  inputMode="numeric"
                  value={level}
                  onChange={(event) => onlyDigits(event.target.value, setLevel)}
                />
                <i>级</i>
              </div>
            </label>
            <label className="form-field">
              <span>升级经验（展示）</span>
              <input
                inputMode="numeric"
                value={upgradeExp}
                onChange={(event) => onlyDigits(event.target.value, setUpgradeExp)}
              />
            </label>
            <label className="form-field is-emphasized">
              <span>获得经验（可用）</span>
              <input
                inputMode="numeric"
                value={currentExp}
                onChange={(event) => onlyDigits(event.target.value, setCurrentExp)}
              />
            </label>
          </div>
          <div className="form-grid two-columns">
            <label className="form-field">
              <span>储备金（参与抵扣）</span>
              <div className="input-with-suffix">
                <input
                  inputMode="numeric"
                  value={reserve}
                  onChange={(event) => onlyDigits(event.target.value, setReserve)}
                />
                <i>两</i>
              </div>
            </label>
            <label className="form-field">
              <span>存银（仅展示，不抵扣）</span>
              <div className="input-with-suffix">
                <input
                  inputMode="numeric"
                  value={cash}
                  onChange={(event) => onlyDigits(event.target.value, setCash)}
                />
                <i>两</i>
              </div>
            </label>
          </div>
          <p className="form-help">
            “获得经验”作为当前可用经验参与差额计算；“升级经验”只用于核对面板。调整当前等级后，若目标等级偏低会自动为你抬高目标。
          </p>
          {error && (
            <div className="form-error" role="alert">
              <CircleAlert size={15} />
              {error}
            </div>
          )}
          <div className="modal-actions">
            <button type="button" className="button button-secondary" onClick={onClose}>
              取消
            </button>
            <button type="submit" className="button button-primary button-compact">
              <Save size={16} />
              保存资料
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}

export function DeleteCharacterDialog({
  name,
  busy,
  onClose,
  onConfirm,
}: {
  name: string;
  busy: boolean;
  onClose: () => void;
  onConfirm: () => void;
}) {
  useEscape(() => {
    if (!busy) onClose();
  });
  return (
    <div
      className="modal-backdrop"
      role="presentation"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget && !busy) onClose();
      }}
    >
      <div
        className="modal confirm-modal"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="delete-title"
      >
        <div className="confirm-icon">
          <Trash2 size={22} />
        </div>
        <h2 id="delete-title">删除「{name}」？</h2>
        <p>这个角色的等级、技能与储备金记录会从本机数据中移除，且无法恢复。其他角色不受影响。</p>
        <div className="modal-actions">
          <button type="button" className="button button-secondary" onClick={onClose} disabled={busy}>
            保留角色
          </button>
          <button
            type="button"
            className="button button-danger button-compact"
            onClick={onConfirm}
            disabled={busy}
          >
            {busy ? "正在删除…" : "确认删除"}
          </button>
        </div>
      </div>
    </div>
  );
}
