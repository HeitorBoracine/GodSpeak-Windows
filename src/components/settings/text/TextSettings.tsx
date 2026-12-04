import React from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { SettingContainer, SettingsGroup, Textarea } from "@/components/ui";
import { ToggleSwitch } from "../../ui/ToggleSwitch";
import { useSettings } from "../../../hooks/useSettings";
import { FillerWordRemoval } from "../FillerWordRemoval";
import { CustomWords } from "../CustomWords";
import { FuzzyCorrection } from "../FuzzyCorrection";
import { PasteMethodSetting } from "../PasteMethod";
import { TypingToolSetting } from "../TypingTool";
import { ClipboardHandlingSetting } from "../ClipboardHandling";
import { AutoSubmit } from "../AutoSubmit";
import { AppendTrailingSpace } from "../AppendTrailingSpace";

/**
 * Aba "Texto", na ordem da do Android: limpeza automática, dicionário e
 * inserção do texto.
 */
export const TextSettings: React.FC = () => {
  const { t } = useTranslation();
  const { settings, updateSetting, isUpdating, refreshSettings } =
    useSettings();
  const [rules, setRules] = React.useState(settings?.text_replacements ?? "");
  React.useEffect(
    () => setRules(settings?.text_replacements ?? ""),
    [settings?.text_replacements],
  );
  // O app aprendeu uma correção sozinho: mostra a regra nova na caixa.
  React.useEffect(() => {
    const unlisten = listen("correction-learned", () => void refreshSettings());
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, [refreshSettings]);
  if (!settings) return null;

  return (
    <div className="max-w-3xl w-full mx-auto space-y-6">
      <SettingsGroup title={t("settings.text.cleanup.title")}>
        <ToggleSwitch
          checked={settings.numbers_to_digits ?? false}
          onChange={(value) => updateSetting("numbers_to_digits", value)}
          isUpdating={isUpdating("numbers_to_digits")}
          label={t("settings.text.numbers.title")}
          description={t("settings.text.numbers.description")}
          descriptionMode="tooltip"
          grouped={true}
        />
        <FillerWordRemoval descriptionMode="tooltip" grouped={true} />
      </SettingsGroup>

      <SettingsGroup title={t("settings.text.dictionary.title")}>
        <SettingContainer
          title={t("settings.text.replacements.title")}
          description={t("settings.text.replacements.description")}
          descriptionMode="tooltip"
          layout="stacked"
          grouped={true}
        >
          <Textarea
            value={rules}
            onChange={(e) => setRules(e.target.value)}
            onBlur={() => updateSetting("text_replacements", rules)}
            placeholder={t("settings.text.replacements.placeholder")}
            rows={6}
            className="w-full"
          />
        </SettingContainer>
        <ToggleSwitch
          checked={settings.learn_corrections ?? false}
          onChange={(value) => updateSetting("learn_corrections", value)}
          isUpdating={isUpdating("learn_corrections")}
          label={t("settings.text.learn.title")}
          description={t("settings.text.learn.description")}
          descriptionMode="tooltip"
          grouped={true}
        />
        <CustomWords descriptionMode="tooltip" grouped />
        <FuzzyCorrection descriptionMode="tooltip" grouped={true} />
      </SettingsGroup>

      <SettingsGroup title={t("settings.text.insertion.title")}>
        <PasteMethodSetting descriptionMode="tooltip" grouped={true} />
        <TypingToolSetting descriptionMode="tooltip" grouped={true} />
        <ClipboardHandlingSetting descriptionMode="tooltip" grouped={true} />
        <ToggleSwitch
          checked={settings.copy_when_no_field ?? true}
          onChange={(value) => updateSetting("copy_when_no_field", value)}
          isUpdating={isUpdating("copy_when_no_field")}
          label={t("settings.text.copyNoField.title")}
          description={t("settings.text.copyNoField.description")}
          descriptionMode="tooltip"
          grouped={true}
        />
        <AutoSubmit descriptionMode="tooltip" grouped={true} />
        <AppendTrailingSpace descriptionMode="tooltip" grouped={true} />
      </SettingsGroup>
    </div>
  );
};
