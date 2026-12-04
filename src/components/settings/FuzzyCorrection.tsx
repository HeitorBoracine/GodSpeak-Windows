import React from "react";
import { useTranslation } from "react-i18next";
import { Dropdown, SettingContainer } from "@/components/ui";
import { ToggleSwitch } from "../ui/ToggleSwitch";
import { useSettings } from "../../hooks/useSettings";

interface FuzzyCorrectionProps {
  descriptionMode?: "tooltip" | "inline";
  grouped?: boolean;
}

// Mesma ideia do Android (ligar/desligar + 3 níveis), guardada num só número:
// o limiar de parecença das palavras. Quase zero = só trocas idênticas.
const OFF = 0.01;
const LEVELS = [
  { id: "conservative", threshold: 0.1 },
  { id: "balanced", threshold: 0.18 },
  { id: "aggressive", threshold: 0.3 },
] as const;

const levelOf = (threshold: number) =>
  threshold <= 0.14
    ? "conservative"
    : threshold <= 0.24
      ? "balanced"
      : "aggressive";

/** "Corrigir palavras parecidas com as da lista" + sensibilidade. */
export const FuzzyCorrection: React.FC<FuzzyCorrectionProps> = ({
  descriptionMode = "tooltip",
  grouped = false,
}) => {
  const { t } = useTranslation();
  const { settings, updateSetting, isUpdating } = useSettings();
  const threshold = settings?.word_correction_threshold ?? 0.18;
  const on = threshold > 0.02;
  const busy = isUpdating("word_correction_threshold");

  return (
    <>
      <ToggleSwitch
        checked={on}
        onChange={(value) =>
          updateSetting("word_correction_threshold", value ? 0.18 : OFF)
        }
        isUpdating={busy}
        label={t("settings.text.fuzzy.title")}
        description={t("settings.text.fuzzy.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
      />
      {on && (
        <SettingContainer
          title={t("settings.text.fuzzy.sensitivity.title")}
          description={t("settings.text.fuzzy.sensitivity.description")}
          descriptionMode={descriptionMode}
          layout="horizontal"
          grouped={grouped}
        >
          <Dropdown
            selectedValue={levelOf(threshold)}
            onSelect={(value) =>
              updateSetting(
                "word_correction_threshold",
                LEVELS.find((l) => l.id === value)?.threshold ?? 0.18,
              )
            }
            options={LEVELS.map((l) => ({
              value: l.id,
              label: t(`settings.text.fuzzy.sensitivity.${l.id}`),
            }))}
            disabled={busy}
          />
        </SettingContainer>
      )}
    </>
  );
};
