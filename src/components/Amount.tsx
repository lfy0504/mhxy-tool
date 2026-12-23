import { compactAmount, exactNumber } from "../lib/format";

export function Amount({
  value,
  className = "",
}: {
  value: number;
  className?: string;
}) {
  const compact = compactAmount(value);
  return (
    <span className={`amount ${className}`}>
      <span>{compact.value}</span>
      {compact.unit && <small>{compact.unit}</small>}
    </span>
  );
}

export function ExactAmount({ value }: { value: number }) {
  return <span className="exact-digits">{exactNumber(value)}</span>;
}

export function compactText(value: number): string {
  const compact = compactAmount(value);
  return `${compact.value}${compact.unit}`;
}
