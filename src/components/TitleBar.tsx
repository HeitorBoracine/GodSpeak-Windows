import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { platform } from "@tauri-apps/plugin-os";
import { getCurrentWindow } from "@tauri-apps/api/window";

/** Altura da barra, em px. Precisa bater com TITLE_BAR_HEIGHT em utils.rs. */
export const TITLE_BAR_HEIGHT = 32;

/** Nome da marca em duas partes (não é texto traduzível). */
const BRAND = ["God", "Speak"] as const;

const isWindows = (() => {
  try {
    return platform() === "windows";
  } catch {
    return false;
  }
})();

interface ControlProps {
  label: string;
  onClick: () => void;
  danger?: boolean;
  children: React.ReactNode;
}

const Control: React.FC<ControlProps> = ({ label, onClick, danger, children }) => (
  <button
    type="button"
    aria-label={label}
    title={label}
    onClick={onClick}
    className={`h-full w-11 flex items-center justify-center text-text/80 transition-colors cursor-default ${
      danger
        ? "hover:bg-error hover:text-white"
        : "hover:bg-logo-primary/20 hover:text-text"
    }`}
  >
    {children}
  </button>
);

/**
 * Barra superior própria do GodSpeak (só no Windows, onde a janela é criada
 * sem a barra nativa). Mostra a marca, arrasta a janela e tem os botões de
 * minimizar, maximizar/restaurar e fechar no estilo do app.
 */
export const TitleBar: React.FC = () => {
  const { t } = useTranslation();
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    if (!isWindows) return;
    const win = getCurrentWindow();
    let unlisten: (() => void) | undefined;
    const sync = () =>
      win
        .isMaximized()
        .then(setMaximized)
        .catch(() => {});
    sync();
    win
      .onResized(sync)
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});
    return () => unlisten?.();
  }, []);

  if (!isWindows) return null;

  const win = getCurrentWindow();

  return (
    <div
      className="flex items-stretch shrink-0 select-none bg-background border-b border-line"
      style={{ height: TITLE_BAR_HEIGHT }}
      onDoubleClick={() => win.toggleMaximize()}
    >
      <div
        data-tauri-drag-region
        className="flex-1 flex items-center gap-2 ps-3 min-w-0"
      >
        <svg
          viewBox="0 0 24 24"
          className="w-4 h-4 shrink-0 text-logo-primary pointer-events-none"
          aria-hidden="true"
        >
          <path
            fill="currentColor"
            d="M12 14c1.66 0 3-1.34 3-3V5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3zm5-3c0 2.76-2.24 5-5 5s-5-2.24-5-5H5c0 3.53 2.61 6.43 6 6.92V21h2v-3.08c3.39-.49 6-3.39 6-6.92h-2z"
          />
        </svg>
        <span className="text-xs font-semibold tracking-tight text-text pointer-events-none">
          {BRAND[0]}
          <span className="text-logo-primary">{BRAND[1]}</span>
        </span>
      </div>
      <div className="flex items-stretch" onDoubleClick={(e) => e.stopPropagation()}>
        <Control label={t("titleBar.minimize")} onClick={() => win.minimize()}>
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
            <path d="M0 5h10" stroke="currentColor" strokeWidth="1" />
          </svg>
        </Control>
        <Control
          label={maximized ? t("titleBar.restore") : t("titleBar.maximize")}
          onClick={() => win.toggleMaximize()}
        >
          {maximized ? (
            <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true" fill="none" stroke="currentColor">
              <path d="M2.5 2.5V0.5h7v7h-2" />
              <rect x="0.5" y="2.5" width="7" height="7" />
            </svg>
          ) : (
            <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true" fill="none" stroke="currentColor">
              <rect x="0.5" y="0.5" width="9" height="9" />
            </svg>
          )}
        </Control>
        <Control label={t("titleBar.close")} onClick={() => win.close()} danger>
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
            <path d="M0 0l10 10M10 0L0 10" stroke="currentColor" strokeWidth="1" />
          </svg>
        </Control>
      </div>
    </div>
  );
};

export default TitleBar;
