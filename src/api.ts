import { invoke } from "@tauri-apps/api/core";
import type {
  AppData,
  Character,
  OcrKind,
  OcrRecognition,
  UpgradePlan,
} from "./types";

export const api = {
  getAppData(): Promise<AppData> {
    return invoke<AppData>("get_app_data");
  },
  addCharacter(): Promise<AppData> {
    return invoke<AppData>("add_character");
  },
  addDemoCharacter(): Promise<AppData> {
    return invoke<AppData>("add_demo_character");
  },
  deleteCharacter(id: string): Promise<AppData> {
    return invoke<AppData>("delete_character", { id });
  },
  selectCharacter(id: string): Promise<AppData> {
    return invoke<AppData>("select_character", { id });
  },
  saveCharacter(character: Character): Promise<AppData> {
    return invoke<AppData>("save_character", { character });
  },
  calculatePlan(character: Character): Promise<UpgradePlan> {
    return invoke<UpgradePlan>("calculate_plan", { character });
  },
  recognizeScreenshot(path: string, kind: OcrKind): Promise<OcrRecognition> {
    return invoke<OcrRecognition>("recognize_screenshot", { path, kind });
  },
  recognizeClipboard(kind?: OcrKind): Promise<OcrRecognition> {
    return invoke<OcrRecognition>("recognize_clipboard", { kind: kind ?? null });
  },
};

export function errorText(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  if (error && typeof error === "object" && "message" in error) {
    const message = (error as { message?: unknown }).message;
    if (typeof message === "string") return message;
  }
  return "操作失败，请稍后重试";
}
