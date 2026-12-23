import { Minus, Plus } from "lucide-react";
import { useEffect, useState } from "react";
import { clamp, parseWholeNumber } from "../lib/format";

type Props = {
  value: number;
  currentLevel: number;
  disabled?: boolean;
  onChange: (value: number) => void;
};

const presets = [69, 89, 109, 129, 155, 175];

export function TargetControl({ value, currentLevel, disabled, onChange }: Props) {
  const [draft, setDraft] = useState(String(value));

  useEffect(() => {
    setDraft(String(value));
  }, [value]);

  const commit = (next: number) => onChange(clamp(next, currentLevel, 175));

  const handleTyped = (raw: string) => {
    const digits = raw.replace(/\D/g, "").slice(0, 3);
    setDraft(digits);
    const parsed = parseWholeNumber(digits);
    if (parsed !== null && parsed >= currentLevel && parsed <= 175) {
      onChange(parsed);
    }
  };

  return (
    <div className="target-control">
      <div className="target-caption">
        <span>TARGET</span>
        目标等级
      </div>
      <div className="target-stepper">
        <button
          type="button"
          className="target-step"
          onClick={() => commit(value - 1)}
          disabled={disabled || value <= currentLevel}
          aria-label="目标等级减一"
        >
          <Minus size={20} />
        </button>
        <div className="target-value">
          <input
            aria-label="目标等级"
            inputMode="numeric"
            value={draft}
            disabled={disabled}
            onChange={(event) => handleTyped(event.target.value)}
            onBlur={() => {
              const parsed = parseWholeNumber(draft);
              if (parsed === null || parsed < currentLevel || parsed > 175) {
                setDraft(String(value));
              }
            }}
          />
          <span>级</span>
        </div>
        <button
          type="button"
          className="target-step"
          onClick={() => commit(value + 1)}
          disabled={disabled || value >= 175}
          aria-label="目标等级加一"
        >
          <Plus size={20} />
        </button>
      </div>
      <div className="target-presets" aria-label="常用目标等级">
        {presets.map((preset) => (
          <button
            key={preset}
            type="button"
            className={`preset-chip ${value === preset ? "is-active" : ""}`}
            disabled={disabled || preset < currentLevel}
            onClick={() => commit(preset)}
            title={preset < currentLevel ? "低于当前等级" : `把目标设为 ${preset} 级`}
          >
            {preset}
          </button>
        ))}
      </div>
    </div>
  );
}
