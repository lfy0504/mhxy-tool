import {
  ArrowLeft,
  ArrowRight,
  BarChart3,
  Bell,
  CalendarDays,
  Check,
  Coins,
  Layers,
  ListChecks,
  Package,
  TrendingUp,
  Wallet,
} from "lucide-react";
import { todayLabel } from "../lib/format";

type Props = {
  kind: "items" | "earnings";
  onBack: () => void;
};

const content = {
  items: {
    kicker: "INVENTORY / RESERVED",
    title: "物品管理",
    description: "给背包和仓库里的每一件东西，留一个清楚的位置。",
    icon: Package,
    stageTitle: "这块位置已经留好，下一版再把物品放进来。",
    stageCopy:
      "菜单入口和本地数据结构都已预留：后续可以把截图里的物品识别成库存，继续记录数量、成本与所在角色，不需要重做角色账本。",
    features: [
      {
        icon: Layers,
        title: "分类库存",
        text: "按角色、仓库和物品类型记录数量，快速知道东西在哪里。",
      },
      {
        icon: Coins,
        title: "成本与估值",
        text: "记录购入成本与参考价，一眼看到每件物品的账面盈亏。",
      },
      {
        icon: Bell,
        title: "贵重物品提醒",
        text: "给高价值、待出售或有时效的物品加上标记，避免遗忘。",
      },
    ],
  },
  earnings: {
    kicker: "DAILY INCOME / RESERVED",
    title: "今日收益",
    description: "今天刷了多少、花了多少，一眼看清。",
    icon: TrendingUp,
    stageTitle: "收益的账本页已经翻好，等你来记第一笔。",
    stageCopy:
      "菜单入口与本地数据结构都已预留：后续按角色录入收入与支出，自动汇总出每天的净收益，和升级规划放在同一本账里。",
    features: [
      {
        icon: ListChecks,
        title: "按角色记账",
        text: "师门、抓鬼、副本等收益分开记录，每个角色的努力都有迹可循。",
      },
      {
        icon: Wallet,
        title: "把成本也算进去",
        text: "点卡、药水、临时符等支出一起扣除，看到的才是净收益。",
      },
      {
        icon: BarChart3,
        title: "每日趋势",
        text: "自动按日期汇总，回看每天的收益变化与累计进度。",
      },
    ],
  },
} as const;

export function PlaceholderPage({ kind, onBack }: Props) {
  const page = content[kind];
  const Icon = page.icon;

  return (
    <div className="content placeholder-content">
      <header className="page-header">
        <div>
          <div className="page-eyebrow">{page.kicker}</div>
          <h1>{page.title}</h1>
          <p>{page.description}</p>
        </div>
        <div className="reserved-chip">
          <span />
          已预留菜单 · 下一阶段
        </div>
      </header>

      <section className={`placeholder-stage is-${kind}`}>
        <div className="placeholder-pattern" aria-hidden="true" />
        <div className="placeholder-main">
          <div className="placeholder-icon">
            <Icon size={34} strokeWidth={1.6} />
          </div>
          <div className="placeholder-kicker">COMING NEXT</div>
          <h2>{page.stageTitle}</h2>
          <p>{page.stageCopy}</p>
          <button type="button" className="button button-primary button-compact" onClick={onBack}>
            <ArrowLeft size={16} />
            回到角色成长
            <ArrowRight size={15} />
          </button>
        </div>
        <div className="placeholder-preview" aria-hidden="true">
          {kind === "items" ? (
            <>
              <div className="mock-panel-head">
                <span>角色库存</span>
                <i>预览</i>
              </div>
              <div className="mock-inventory">
                {[0, 1, 2, 3, 4, 5].map((index) => (
                  <div key={index} className={`mock-item-cell cell-${index}`}>
                    <span>{index + 1}</span>
                    <i />
                  </div>
                ))}
              </div>
              <div className="mock-row">
                <span>数量 / 成本 / 所在仓库</span>
                <b>待记录</b>
              </div>
            </>
          ) : (
            <>
              <div className="mock-panel-head">
                <span>
                  <CalendarDays size={14} />
                  {todayLabel()}
                </span>
                <i>预览</i>
              </div>
              <div className="mock-income-total">
                <span>今日净收益</span>
                <b>
                  <small>— —</small>
                  两
                </b>
              </div>
              <div className="mock-income-split">
                <div>
                  <span>收入</span>
                  <b>— —</b>
                </div>
                <div>
                  <span>支出</span>
                  <b>— —</b>
                </div>
              </div>
              <div className="mock-bars">
                {[38, 62, 48, 76, 56, 84, 66].map((height, index) => (
                  <i key={index} style={{ height: `${height}%` }} />
                ))}
              </div>
            </>
          )}
        </div>
      </section>

      <section className="placeholder-plan">
        <div className="placeholder-plan-heading">
          <div>
            <span>NEXT VERSION</span>
            <h2>已经为它留好的位置</h2>
          </div>
          <p>菜单不是摆设：点进来就能看到后续会做什么，也会保留你已经建立的角色资料。</p>
        </div>
        <div className="placeholder-features">
          {page.features.map((feature) => {
            const FeatureIcon = feature.icon;
            return (
              <article key={feature.title}>
                <div className="feature-check">
                  <Check size={16} />
                </div>
                <div className="feature-icon">
                  <FeatureIcon size={20} />
                </div>
                <h3>{feature.title}</h3>
                <p>{feature.text}</p>
                <span>已预留</span>
              </article>
            );
          })}
        </div>
      </section>
    </div>
  );
}
