import React from "react";
import { useTranslation } from "react-i18next";
import { type } from "@tauri-apps/plugin-os";
import { SettingsGroup } from "../../ui/SettingsGroup";
import { ShortcutInput } from "../ShortcutInput";
import { ShortcutActivationSetting } from "../ShortcutActivation";
import { ShowOverlay } from "../ShowOverlay";

/**
 * Aba "Atalho": o equivalente da aba "Botão" do Android. Lá o ditado começa no
 * botão flutuante; aqui, no atalho de teclado e na janelinha de gravação.
 */
export const ShortcutSettings: React.FC = () => {
  const { t } = useTranslation();
  const isLinux = type() === "linux";

  return (
    <div className="max-w-3xl w-full mx-auto space-y-6">
      <SettingsGroup title={t("settings.shortcut.use.title")}>
        <ShortcutInput shortcutId="transcribe" grouped={true} />
        <ShortcutActivationSetting descriptionMode="tooltip" grouped={true} />
        {/* O atalho de cancelar fica oculto no Linux por instabilidade dos atalhos dinâmicos. */}
        {!isLinux && <ShortcutInput shortcutId="cancel" grouped={true} />}
      </SettingsGroup>
      <SettingsGroup title={t("settings.shortcut.window.title")}>
        <ShowOverlay descriptionMode="tooltip" grouped={true} />
      </SettingsGroup>
    </div>
  );
};
