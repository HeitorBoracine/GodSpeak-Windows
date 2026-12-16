import { create } from "zustand";
import { check } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { arch, platform } from "@tauri-apps/plugin-os";
import { commands } from "@/bindings";
import {
  resolvePortableInstallerUrl,
  PORTABLE_RELEASES_URL,
} from "@/components/update-checker/portableInstaller";

/** Quanto esperar a resposta do GitHub antes de desistir (não deixa a tela presa em "Verificando"). */
const CHECK_TIMEOUT_MS = 15_000;

export type UpdateStatus =
  | "idle"
  | "checking"
  | "upToDate"
  | "available"
  | "installing";

interface UpdateState {
  status: UpdateStatus;
  /** 0 a 100 enquanto baixa. */
  progress: number;
  portableInstallerUrl: string;
  /** Só uma verificação por vez, para o rodapé e a aba Sobre mostrarem sempre o mesmo estado. */
  checkNow: (manual: boolean) => Promise<void>;
  /** "portable": instalação portátil, o usuário baixa o instalador à mão. */
  install: () => Promise<"portable" | "done" | "error">;
}

const withTimeout = <T,>(promise: Promise<T>, ms: number): Promise<T> =>
  new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error("timeout")), ms);
    promise.then(
      (value) => {
        clearTimeout(timer);
        resolve(value);
      },
      (error) => {
        clearTimeout(timer);
        reject(error);
      },
    );
  });

let upToDateTimer: ReturnType<typeof setTimeout> | undefined;

export const useUpdateStore = create<UpdateState>((set, get) => ({
  status: "idle",
  progress: 0,
  portableInstallerUrl: PORTABLE_RELEASES_URL,

  checkNow: async (manual) => {
    const { status } = get();
    if (status === "checking" || status === "installing") return;
    if (upToDateTimer) clearTimeout(upToDateTimer);
    set({ status: "checking" });
    try {
      const update = await withTimeout(check(), CHECK_TIMEOUT_MS);
      if (update) {
        set({
          status: "available",
          portableInstallerUrl: resolvePortableInstallerUrl(
            update.rawJson,
            platform(),
            arch(),
          ),
        });
      } else if (manual) {
        set({ status: "upToDate" });
        upToDateTimer = setTimeout(() => {
          if (get().status === "upToDate") set({ status: "idle" });
        }, 3000);
      } else {
        set({ status: "idle" });
      }
    } catch (error) {
      console.error("Failed to check for updates:", error);
      set({ status: "idle" });
    }
  },

  install: async () => {
    if (await commands.isPortable()) return "portable";
    set({ status: "installing", progress: 0 });
    let downloaded = 0;
    let total = 0;
    try {
      const update = await withTimeout(check(), CHECK_TIMEOUT_MS);
      if (!update) {
        set({ status: "idle", progress: 0 });
        return "done";
      }
      await update.downloadAndInstall((event) => {
        if (event.event === "Started") {
          downloaded = 0;
          total = event.data.contentLength ?? 0;
        } else if (event.event === "Progress") {
          downloaded += event.data.chunkLength;
          const progress =
            total > 0 ? Math.round((downloaded / total) * 100) : 0;
          set({ progress: Math.min(progress, 100) });
        }
      });
      await relaunch();
      return "done";
    } catch (error) {
      console.error("Failed to install update:", error);
      set({ status: "available", progress: 0 });
      return "error";
    }
  },
}));
