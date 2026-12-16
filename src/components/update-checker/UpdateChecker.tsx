import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { ProgressBar } from "../shared";
import { Button } from "../ui/Button";
import { useSettings } from "../../hooks/useSettings";
import { useUpdateStore } from "../../stores/updateStore";
import { PORTABLE_RELEASES_URL } from "./portableInstaller";

interface UpdateCheckerProps {
  className?: string;
  /** "inline": texto clicável do rodapé. "button": botão (aba Sobre). */
  variant?: "inline" | "button";
  /**
   * Só a instância do rodapé (sempre montada) faz a verificação ao abrir o app e reage ao evento
   * "check-for-updates". A do botão em Sobre só mostra e dispara o estado compartilhado.
   */
  isPrimary?: boolean;
}

// A verificação de um app que já foi checado nesta sessão não se repete ao reabrir uma tela.
let startupCheckDone = false;

const UpdateChecker: React.FC<UpdateCheckerProps> = ({
  className = "",
  variant = "inline",
  isPrimary = true,
}) => {
  const { t } = useTranslation();
  const { status, progress, portableInstallerUrl, checkNow, install } =
    useUpdateStore();
  const [showPortableUpdateDialog, setShowPortableUpdateDialog] =
    useState(false);

  const { settings, isLoading, updateChecksLocked } = useSettings();
  // Wait for the lock state too (null = not loaded yet), otherwise the first
  // render could fire an update check before HANDY_DISABLE_UPDATER is known.
  const settingsLoaded =
    !isLoading && settings !== null && updateChecksLocked !== null;
  // Forced-off by system configuration (HANDY_DISABLE_UPDATER) overrides the
  // stored preference without persisting it, mirroring the backend's effective
  // updater state.
  const updateChecksEnabled =
    (settings?.update_checks_enabled ?? false) && updateChecksLocked === false;

  useEffect(() => {
    if (!isPrimary || !settingsLoaded || !updateChecksEnabled) return;
    if (!startupCheckDone) {
      startupCheckDone = true;
      void checkNow(false);
    }
    const unlisten = listen("check-for-updates", () => {
      void checkNow(true);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [isPrimary, settingsLoaded, updateChecksEnabled, checkNow]);

  const isChecking = status === "checking";
  const isInstalling = status === "installing";
  const updateAvailable = status === "available";
  const showUpToDate = status === "upToDate";
  const downloadProgress = progress;

  const handleManualUpdateCheck = () => {
    if (updateChecksEnabled) void checkNow(true);
  };

  const installUpdate = async () => {
    if (!updateChecksEnabled) return;
    if ((await install()) === "portable") setShowPortableUpdateDialog(true);
  };

  // Update status functions
  const getUpdateStatusText = () => {
    if (!updateChecksEnabled) {
      return t("footer.updateCheckingDisabled");
    }
    if (isInstalling) {
      return downloadProgress > 0 && downloadProgress < 100
        ? t("footer.downloading", {
            progress: downloadProgress.toString().padStart(3),
          })
        : downloadProgress === 100
          ? t("footer.installing")
          : t("footer.preparing");
    }
    if (isChecking) return t("footer.checkingUpdates");
    if (showUpToDate) return t("footer.upToDate");
    if (updateAvailable) return t("footer.updateAvailableShort");
    return t("footer.checkForUpdates");
  };

  const getUpdateStatusAction = () => {
    if (!updateChecksEnabled) return undefined;
    if (updateAvailable && !isInstalling) return installUpdate;
    if (!isChecking && !isInstalling && !updateAvailable)
      return handleManualUpdateCheck;
    return undefined;
  };

  const isUpdateDisabled = !updateChecksEnabled || isChecking || isInstalling;
  const isUpdateClickable =
    !isUpdateDisabled && (updateAvailable || (!isChecking && !showUpToDate));

  // When no installer could be resolved for this target the button falls back to
  // the releases index, so the dialog has to say "browse" rather than "download".
  const hasDirectInstaller = portableInstallerUrl !== PORTABLE_RELEASES_URL;

  return (
    <>
      {showPortableUpdateDialog && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50">
          <div className="bg-background border border-line rounded-lg p-6 max-w-md w-full mx-4 space-y-4">
            <h2 className="text-base font-semibold">
              {t("footer.portableUpdateTitle")}
            </h2>
            <p className="text-sm text-ink-2">
              {hasDirectInstaller
                ? t("footer.portableUpdateMessage")
                : t("footer.portableUpdateBrowseMessage")}
            </p>
            <div className="flex gap-2 justify-end">
              <button
                className="px-3 py-1.5 text-sm rounded border border-line hover:bg-wash transition-colors"
                onClick={() => setShowPortableUpdateDialog(false)}
              >
                {t("common.close")}
              </button>
              <button
                className="px-3 py-1.5 text-sm rounded bg-logo-primary text-white hover:bg-logo-primary/80 transition-colors"
                onClick={() => {
                  openUrl(portableInstallerUrl);
                  setShowPortableUpdateDialog(false);
                }}
              >
                {hasDirectInstaller
                  ? t("footer.portableUpdateButton")
                  : t("footer.portableUpdateBrowseButton")}
              </button>
            </div>
          </div>
        </div>
      )}
      <div className={`flex items-center gap-3 ${className}`}>
        {variant === "button" ? (
          <Button
            variant={updateAvailable ? "primary" : "secondary"}
            size="md"
            onClick={getUpdateStatusAction()}
            disabled={isUpdateDisabled || (!updateAvailable && showUpToDate)}
          >
            {getUpdateStatusText()}
          </Button>
        ) : isUpdateClickable ? (
          <button
            onClick={getUpdateStatusAction()}
            disabled={isUpdateDisabled}
            className={`transition-colors disabled:opacity-50 tabular-nums ${
              updateAvailable
                ? "text-logo-primary hover:text-logo-primary font-medium"
                : "text-ink-2 hover:text-text"
            }`}
          >
            {getUpdateStatusText()}
          </button>
        ) : (
          <span className="text-ink-2 tabular-nums">
            {getUpdateStatusText()}
          </span>
        )}

        {isInstalling && downloadProgress > 0 && downloadProgress < 100 && (
          <ProgressBar
            progress={[
              {
                id: "update",
                percentage: downloadProgress,
              },
            ]}
            size="large"
          />
        )}
      </div>
    </>
  );
};

export default UpdateChecker;
