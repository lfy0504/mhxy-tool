import {
  HardDrive,
  Package,
  Plus,
  Sparkles,
  Swords,
  Trash2,
  TrendingUp,
  UserRound,
} from "lucide-react";
import type { AppData, Character, PageKey } from "../types";

type Props = {
  data: AppData;
  page: PageKey;
  busy: boolean;
  saveState: "idle" | "saving" | "saved" | "error";
  onNavigate: (page: PageKey) => void;
  onSelect: (id: string) => void;
  onAdd: () => void;
  onDelete: (id: string) => void;
};

const navigation: { key: PageKey; label: string; hint?: string; icon: typeof Swords }[] = [
  { key: "growth", label: "角色成长", icon: Swords },
  { key: "items", label: "物品管理", hint: "预留", icon: Package },
  { key: "earnings", label: "今日收益", hint: "预留", icon: TrendingUp },
];

export function Sidebar({
  data,
  page,
  busy,
  saveState,
  onNavigate,
  onSelect,
  onAdd,
  onDelete,
}: Props) {
  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-seal" aria-hidden="true">
          梦
        </div>
        <div>
          <div className="brand-name">梦幻成长账本</div>
          <div className="brand-kicker">
            <Sparkles size={11} strokeWidth={2.2} />
            MHXY · GROWTH LEDGER
          </div>
        </div>
      </div>

      <nav className="main-nav" aria-label="主导航">
        <div className="sidebar-caption">工作台</div>
        {navigation.map((item) => {
          const Icon = item.icon;
          return (
            <button
              key={item.key}
              type="button"
              className={`nav-item ${page === item.key ? "is-active" : ""}`}
              onClick={() => onNavigate(item.key)}
              aria-current={page === item.key ? "page" : undefined}
            >
              <Icon size={18} strokeWidth={1.9} />
              <span>{item.label}</span>
              {item.hint && <span className="nav-hint">{item.hint}</span>}
            </button>
          );
        })}
      </nav>

      <section className="character-section" aria-label="角色列表">
        <div className="character-heading">
          <span>
            我的角色 <small>{data.characters.length}</small>
          </span>
          <button
            type="button"
            className="icon-button icon-button-on-dark"
            onClick={onAdd}
            disabled={busy}
            title="新建角色"
            aria-label="新建角色"
          >
            <Plus size={17} />
          </button>
        </div>
        <div className="character-list">
          {data.characters.length === 0 && (
            <div className="character-list-empty">
              <UserRound size={19} />
              <span>还没有角色，先添加一位吧</span>
            </div>
          )}
          {data.characters.map((character: Character) => {
            const active = data.selectedId === character.id;
            return (
              <div
                key={character.id}
                className={`character-row ${active ? "is-active" : ""}`}
              >
                <button
                  type="button"
                  className="character-main"
                  onClick={() => onSelect(character.id)}
                  disabled={busy}
                  aria-current={active ? "true" : undefined}
                  title={`切换到 ${character.name}`}
                >
                  <span
                    className={`mini-avatar tone-${character.id.charCodeAt(0) % 3}${
                      character.avatar ? " has-avatar" : ""
                    }`}
                  >
                    {character.avatar ? (
                      <img src={character.avatar} alt="" />
                    ) : (
                      character.name.slice(0, 1) || "角"
                    )}
                  </span>
                  <span className="character-copy">
                    <span className="character-name">{character.name || "未命名角色"}</span>
                    <span className="character-meta">
                      Lv.{character.level} <i>·</i> {character.sect || "待识别"}
                    </span>
                  </span>
                </button>
                <button
                  type="button"
                  className="character-delete"
                  onClick={() => onDelete(character.id)}
                  disabled={busy}
                  title={`删除 ${character.name}`}
                  aria-label={`删除 ${character.name}`}
                >
                  <Trash2 size={14} />
                </button>
              </div>
            );
          })}
        </div>
      </section>

      <div className="sidebar-footer">
        <div className="local-icon">
          <HardDrive size={17} />
        </div>
        <div>
          <div className="local-title">仅保存在这台电脑</div>
          <div className="local-subtitle">
            <span
              className={`save-dot ${
                saveState === "saving"
                  ? "is-saving"
                  : saveState === "error"
                    ? "is-error"
                    : ""
              }`}
            />
            {saveState === "saving"
              ? "正在保存…"
              : saveState === "error"
                ? "保存失败"
                : saveState === "saved"
                  ? "已自动保存"
                  : "本地数据 · 自动保存"}
          </div>
        </div>
      </div>
    </aside>
  );
}
