import { open } from "@tauri-apps/plugin-dialog";
import { CircleAlert, CircleCheck, Info, LoaderCircle, RefreshCw, X } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { api, errorText } from "./api";
import { CharacterPage } from "./components/CharacterPage";
import { DeleteCharacterDialog, EditCharacterDialog } from "./components/Dialogs";
import { PlaceholderPage } from "./components/PlaceholderPage";
import { Sidebar } from "./components/Sidebar";
import { defaultTargetLevel } from "./lib/format";
import { getSkillCatalog } from "./skillCatalog";
import type {
  AppData,
  Character,
  OcrBusy,
  OcrCardStatus,
  OcrKind,
  OcrRecognition,
  OcrStatusMap,
  PageKey,
  UpgradePlan,
} from "./types";

type SaveState = "idle" | "saving" | "saved" | "error";
type ToastTone = "info" | "success" | "error";
type ToastMessage = { id: number; tone: ToastTone; text: string };

function emptyOcrStatus(): OcrStatusMap {
  return {
    character: { state: "idle" },
    skills: { state: "idle" },
    bag: { state: "idle" },
  };
}

function basename(path: string): string {
  return path.split(/[\\/]/).pop() || path;
}

export default function App() {
  const [data, setData] = useState<AppData | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [page, setPage] = useState<PageKey>("growth");
  const [plan, setPlan] = useState<UpgradePlan | null>(null);
  const [planError, setPlanError] = useState<string | null>(null);
  const [planLoading, setPlanLoading] = useState(false);
  const [ocrStatus, setOcrStatus] = useState<OcrStatusMap>(emptyOcrStatus);
  const [ocrBusy, setOcrBusy] = useState<OcrBusy | null>(null);
  const [saveState, setSaveState] = useState<SaveState>("idle");
  const [manualSaving, setManualSaving] = useState(false);
  const [busy, setBusy] = useState(false);
  const [editOpen, setEditOpen] = useState(false);
  const [deleteId, setDeleteId] = useState<string | null>(null);
  const [deleteBusy, setDeleteBusy] = useState(false);
  const [toast, setToast] = useState<ToastMessage | null>(null);

  const dataRef = useRef<AppData | null>(null);
  const ocrStatusRef = useRef<OcrStatusMap>(ocrStatus);
  ocrStatusRef.current = ocrStatus;
  const planSeq = useRef(0);
  const saveChain = useRef<Promise<void>>(Promise.resolve());
  const pendingSaves = useRef(0);

  const active = data?.characters.find((character) => character.id === data.selectedId) ?? null;
  const deleteTarget = data?.characters.find((character) => character.id === deleteId) ?? null;

  const applyData = useCallback((next: AppData) => {
    dataRef.current = next;
    setData(next);
  }, []);

  const showToast = useCallback((text: string, tone: ToastTone = "info") => {
    setToast({ id: Date.now() + Math.random(), tone, text });
  }, []);

  useEffect(() => {
    let alive = true;
    api
      .getAppData()
      .then((next) => {
        if (!alive) return;
        applyData(next);
        setLoadError(null);
      })
      .catch((error) => {
        if (alive) setLoadError(errorText(error));
      });
    return () => {
      alive = false;
    };
  }, [applyData]);

  useEffect(() => {
    const seq = ++planSeq.current;
    if (!active) {
      setPlan(null);
      setPlanError(null);
      setPlanLoading(false);
      return;
    }
    setPlanLoading(true);
    api
      .calculatePlan(active)
      .then((nextPlan) => {
        if (seq !== planSeq.current) return;
        setPlan(nextPlan);
        setPlanError(null);
        setPlanLoading(false);
      })
      .catch((error) => {
        if (seq !== planSeq.current) return;
        setPlan(null);
        setPlanError(errorText(error));
        setPlanLoading(false);
      });
  }, [active]);

  useEffect(() => {
    if (!toast) return;
    const timeout = window.setTimeout(() => {
      setToast((current) => (current?.id === toast.id ? null : current));
    }, 5600);
    return () => window.clearTimeout(timeout);
  }, [toast]);

  const queueSave = useCallback(
    (nextCharacter: Character): Promise<boolean> => {
      pendingSaves.current += 1;
      setSaveState("saving");
      const run = async (): Promise<boolean> => {
        try {
          await api.saveCharacter(nextCharacter);
          pendingSaves.current = Math.max(0, pendingSaves.current - 1);
          if (pendingSaves.current === 0) setSaveState("saved");
          return true;
        } catch (error) {
          pendingSaves.current = Math.max(0, pendingSaves.current - 1);
          if (pendingSaves.current === 0) setSaveState("error");
          showToast(`保存失败：${errorText(error)}`, "error");
          return false;
        }
      };
      const result = saveChain.current.then(run, run);
      saveChain.current = result.then(() => undefined);
      return result;
    },
    [showToast],
  );

  const applyLocalCharacter = useCallback(
    (nextCharacter: Character, persist = true): Promise<boolean> => {
      const current = dataRef.current;
      if (!current) return Promise.resolve(false);
      const nextData: AppData = {
        ...current,
        selectedId: nextCharacter.id,
        characters: current.characters.map((character) =>
          character.id === nextCharacter.id ? nextCharacter : character,
        ),
      };
      applyData(nextData);
      return persist ? queueSave(nextCharacter) : Promise.resolve(true);
    },
    [applyData, queueSave],
  );

  const updateActive = useCallback(
    (updater: (character: Character) => Character) => {
      const current = dataRef.current;
      const existing = current?.characters.find(
        (character) => character.id === current.selectedId,
      );
      if (!existing) return;
      applyLocalCharacter({ ...updater(existing), updatedAt: Date.now() });
    },
    [applyLocalCharacter],
  );

  const handleSaveNow = useCallback(async () => {
    if (manualSaving) return;
    const current = dataRef.current;
    const existing = current?.characters.find(
      (character) => character.id === current.selectedId,
    );
    if (!existing) {
      showToast("当前没有可以保存的角色。", "info");
      return;
    }
    setManualSaving(true);
    try {
      const saved = await applyLocalCharacter({ ...existing, updatedAt: Date.now() });
      if (saved) {
        showToast(`已保存「${existing.name || "当前账号"}」的计算状态。`, "success");
      }
    } finally {
      setManualSaving(false);
    }
  }, [applyLocalCharacter, manualSaving, showToast]);

  const resetOcrStatus = useCallback(() => {
    setOcrStatus(emptyOcrStatus());
  }, []);

  const handleAdd = useCallback(async () => {
    if (busy || ocrBusy) return;
    setBusy(true);
    try {
      await saveChain.current;
      const next = await api.addCharacter();
      applyData(next);
      resetOcrStatus();
      setPage("growth");
      showToast("已新建空白角色，可以在“编辑资料”里填写，也可以直接导入人物截图。", "success");
    } catch (error) {
      showToast(`新建角色失败：${errorText(error)}`, "error");
    } finally {
      setBusy(false);
    }
  }, [applyData, busy, ocrBusy, resetOcrStatus, showToast]);

  const handleDemo = useCallback(async () => {
    if (busy || ocrBusy) return;
    setBusy(true);
    try {
      await saveChain.current;
      const next = await api.addDemoCharacter();
      applyData(next);
      resetOcrStatus();
      setPage("growth");
      showToast("已载入三张截图的示例角色，数字都可以继续编辑。", "success");
    } catch (error) {
      showToast(`载入示例失败：${errorText(error)}`, "error");
    } finally {
      setBusy(false);
    }
  }, [applyData, busy, ocrBusy, resetOcrStatus, showToast]);

  const handleSelect = useCallback(
    (id: string) => {
      const current = dataRef.current;
      if (!current || !current.characters.some((character) => character.id === id)) return;
      if (current.selectedId === id) {
        setPage("growth");
        return;
      }
      applyData({ ...current, selectedId: id });
      setPage("growth");
      resetOcrStatus();
      setPlan(null);
      void saveChain.current
        .then(() => api.selectCharacter(id))
        .catch((error) => showToast(`切换角色后保存失败：${errorText(error)}`, "error"));
    },
    [applyData, resetOcrStatus, showToast],
  );

  const handleDeleteConfirm = useCallback(async () => {
    if (!deleteId || deleteBusy) return;
    setDeleteBusy(true);
    try {
      await saveChain.current;
      const next = await api.deleteCharacter(deleteId);
      applyData(next);
      setDeleteId(null);
      resetOcrStatus();
      setEditOpen(false);
      showToast("角色已删除。", "success");
    } catch (error) {
      showToast(`删除失败：${errorText(error)}`, "error");
    } finally {
      setDeleteBusy(false);
    }
  }, [applyData, deleteBusy, deleteId, resetOcrStatus, showToast]);

  const applyOcrRecognition = useCallback(
    (targetId: string, result: OcrRecognition, sourceLabel: string) => {
      const latest = dataRef.current;
      const fresh = latest?.characters.find((character) => character.id === targetId);
      if (!fresh) throw new Error("识别期间角色已被删除，结果没有写入，请重试。");

      const next: Character = { ...fresh, updatedAt: Date.now() };
      let detail = "";
      const keptManualName = result.kind === "character" && fresh.nameManuallyEdited;
      if (result.kind === "character") {
        if (!keptManualName) {
          next.name = result.name;
        }
        next.sect = result.sect;
        next.level = result.level;
        next.upgradeExp = result.upgradeExp;
        next.currentExp = result.currentExp;
        if (next.targetLevel < result.level) {
          next.targetLevel = defaultTargetLevel(result.level);
        }
        detail = `${next.name} · Lv.${result.level} · ${result.currentExp.toLocaleString("zh-CN")} 经验${
          keptManualName ? " · 角色名保留手动设置" : ""
        }`;
      } else if (result.kind === "skills") {
        const levels = new Map(result.levels.map((skill) => [skill.slot, skill.level]));
        next.skills = next.skills.map((skill) => ({
          ...skill,
          level: levels.get(skill.slot) ?? skill.level,
        }));
        const topSkills = getSkillCatalog(next.sect)
          .slice(0, 3)
          .map(
            (meta) =>
              `${meta.name} ${next.skills.find((skill) => skill.slot === meta.slot)?.level ?? 0}`,
          );
        detail = `7 项技能已按攻略顺序填入（${topSkills.join(" · ")} …）`;
      } else {
        next.reserve = result.reserve;
        next.cash = result.cash;
        if (result.avatar) next.avatar = result.avatar;
        detail = `储备金 ${result.reserve.toLocaleString("zh-CN")} 两 · 存银 ${result.cash.toLocaleString("zh-CN")} 两${
          result.avatar ? " · 头像已更新" : ""
        }`;
      }

      applyLocalCharacter(next, true);
      const status: OcrCardStatus = {
        state: "done",
        fileName: sourceLabel,
        detail,
      };
      setOcrStatus((previous) => ({ ...previous, [result.kind]: status }));
      const warnings = keptManualName
        ? result.warnings.filter((warning) => !warning.includes("角色名"))
        : result.warnings;
      if (warnings.length > 0) {
        showToast(
          `已填入识别结果。提醒：${warnings.join("；")}${keptManualName ? " 角色名已保留手动设置。" : ""}`,
          "info",
        );
      } else if (keptManualName) {
        showToast("截图识别完成，角色名已保留手动设置。", "success");
      } else {
        showToast("截图识别完成，字段已填入当前角色。", "success");
      }
    },
    [applyLocalCharacter, showToast],
  );

  const handleRecognize = useCallback(
    async (kind: OcrKind) => {
      if (ocrBusy) return;
      const previousStatus = ocrStatusRef.current[kind];
      setOcrBusy(kind);
      setOcrStatus((previous) => ({
        ...previous,
        [kind]: { state: "working" },
      }));
      try {
        const selected = await open({
          multiple: false,
          directory: false,
          title: "选择游戏窗口截图",
        });
        if (!selected) {
          setOcrStatus((previous) => ({
            ...previous,
            [kind]: previousStatus.state === "working" ? { state: "idle" } : previousStatus,
          }));
          return;
        }
        const path = Array.isArray(selected) ? selected[0] : selected;
        let current = dataRef.current;
        if (!current) throw new Error("本地数据尚未加载，请稍后重试。");
        const selectedId = current.selectedId;
        let target =
          current.characters.find((character) => character.id === selectedId) ?? null;

        if (!target && kind === "character") {
          const added = await api.addCharacter();
          applyData(added);
          current = added;
          target =
            current.characters.find((character) => character.id === current?.selectedId) ?? null;
          setOcrStatus({ ...emptyOcrStatus(), [kind]: { state: "working" } });
        }
        if (!target) {
          throw new Error("请先选择一张人物状态截图创建角色，或点击“新建角色”后再识别。");
        }

        const result = await api.recognizeScreenshot(path, kind);
        applyOcrRecognition(target.id, result, basename(path));
      } catch (error) {
        const message = errorText(error);
        setOcrStatus((previous) => ({
          ...previous,
          [kind]: { state: "error", error: message },
        }));
        showToast(message, "error");
      } finally {
        setOcrBusy(null);
      }
    },
    [applyData, applyOcrRecognition, ocrBusy, showToast],
  );

  const handlePasteScreenshot = useCallback(async () => {
    if (ocrBusy) {
      showToast("正在识别上一张截图，请稍候再粘贴。", "info");
      return;
    }
    setOcrBusy("clipboard");
    try {
      // The Rust command reads the system clipboard directly and never sends the image
      // anywhere: it becomes a temporary local PNG for Windows OCR and is then removed.
      const result = await api.recognizeClipboard();
      const current = dataRef.current;
      if (!current) throw new Error("本地数据尚未加载，请稍后重试。");
      const selectedId = current.selectedId;
      let target =
        current.characters.find((character) => character.id === selectedId) ?? null;
      if (!target) {
        if (result.kind !== "character") {
          const label = result.kind === "skills" ? "师门技能" : "道具行囊";
          throw new Error(
            `剪贴板里看起来是${label}截图。请先粘贴人物状态截图，或点击“新建角色”后再粘贴这张图。`,
          );
        }
        const added = await api.addCharacter();
        applyData(added);
        const addedId = added.selectedId;
        target =
          added.characters.find((character) => character.id === addedId) ?? null;
        setOcrStatus({ ...emptyOcrStatus(), [result.kind]: { state: "working" } });
      }
      if (!target) throw new Error("没有找到可写入的角色，请先新建角色后重试。");
      applyOcrRecognition(target.id, result, "剪贴板图片");
    } catch (error) {
      showToast(errorText(error), "error");
    } finally {
      setOcrBusy(null);
    }
  }, [applyData, applyOcrRecognition, ocrBusy, showToast]);

  useEffect(() => {
    // Ctrl+V with an image on the clipboard imports it without a file dialog. Text paste
    // into the editable fields is untouched: we only intercept paste events containing an image.
    if (!data || page !== "growth" || editOpen || deleteId) return;
    const onPaste = (event: ClipboardEvent) => {
      const files = Array.from(event.clipboardData?.files ?? []);
      const items = Array.from(event.clipboardData?.items ?? []);
      const hasImage =
        files.some((file) => file.type.startsWith("image/")) ||
        items.some((item) => item.kind === "file" && item.type.startsWith("image/"));
      if (!hasImage) return;
      event.preventDefault();
      void handlePasteScreenshot();
    };
    window.addEventListener("paste", onPaste);
    return () => window.removeEventListener("paste", onPaste);
  }, [data, deleteId, editOpen, handlePasteScreenshot, page]);

  if (!data) {
    return (
      <div className="boot-screen">
        <div className="boot-seal">梦</div>
        {loadError ? (
          <>
            <CircleAlert size={22} />
            <h1>账本没有成功打开</h1>
            <p>{loadError}</p>
            <button type="button" className="button button-primary" onClick={() => window.location.reload()}>
              <RefreshCw size={16} />
              重新加载
            </button>
          </>
        ) : (
          <>
            <LoaderCircle size={22} className="spin" />
            <h1>正在打开账本…</h1>
            <p>读取本机的角色与升级记录</p>
          </>
        )}
      </div>
    );
  }

  return (
    <div className="app-shell">
      <Sidebar
        data={data}
        page={page}
        busy={busy || ocrBusy !== null}
        saveState={saveState}
        onNavigate={(nextPage) => {
          setPage(nextPage);
          setEditOpen(false);
        }}
        onSelect={(id) => {
          setEditOpen(false);
          handleSelect(id);
        }}
        onAdd={() => void handleAdd()}
        onDelete={(id) => setDeleteId(id)}
      />

      <main className="main-area">
        {page === "growth" ? (
          <CharacterPage
            active={active}
            plan={plan}
            planError={planError}
            planLoading={planLoading}
            ocrStatus={ocrStatus}
            ocrBusy={ocrBusy}
            onUpdate={updateActive}
            onRecognize={(kind) => void handleRecognize(kind)}
            onPasteScreenshot={() => void handlePasteScreenshot()}
            onEdit={() => setEditOpen(true)}
            onNotify={(message) => showToast(message, "info")}
            onSave={() => void handleSaveNow()}
            saving={manualSaving}
            onAdd={() => void handleAdd()}
            onDemo={() => void handleDemo()}
          />
        ) : (
          <PlaceholderPage kind={page} onBack={() => setPage("growth")} />
        )}
      </main>

      {editOpen && active && (
        <EditCharacterDialog
          key={active.id}
          character={active}
          onClose={() => setEditOpen(false)}
          onSave={(edited) => {
            setEditOpen(false);
            applyLocalCharacter({ ...edited, updatedAt: Date.now() });
            showToast("角色资料已更新。", "success");
          }}
        />
      )}

      {deleteTarget && (
        <DeleteCharacterDialog
          name={deleteTarget.name || "未命名角色"}
          busy={deleteBusy}
          onClose={() => {
            if (!deleteBusy) setDeleteId(null);
          }}
          onConfirm={() => void handleDeleteConfirm()}
        />
      )}

      {toast && (
        <div className={`toast is-${toast.tone}`} role="status" aria-live="polite">
          {toast.tone === "error" ? (
            <CircleAlert size={18} />
          ) : toast.tone === "success" ? (
            <CircleCheck size={18} />
          ) : (
            <Info size={18} />
          )}
          <p>{toast.text}</p>
          <button
            type="button"
            aria-label="关闭提示"
            onClick={() => setToast((current) => (current?.id === toast.id ? null : current))}
          >
            <X size={15} />
          </button>
        </div>
      )}
    </div>
  );
}
