import React from "react";
import { useTranslation } from "react-i18next";
import { Slider } from "../ui/Slider";
import { useSettings } from "../../hooks/useSettings";

interface RecordingTailProps {
  descriptionMode?: "tooltip" | "inline";
  grouped?: boolean;
}

/** "Gravar um pouco depois de soltar": segue gravando um instante após soltar o atalho. */
export const RecordingTail: React.FC<RecordingTailProps> = ({
  descriptionMode = "tooltip",
  grouped = false,
}) => {
  const { t } = useTranslation();
  const { settings, updateSetting, resetSetting, isUpdating } = useSettings();

  return (
    <Slider
      value={settings?.extra_recording_buffer_ms ?? 0}
      onChange={(value) => updateSetting("extra_recording_buffer_ms", value)}
      onReset={() => resetSetting("extra_recording_buffer_ms")}
      isResetting={isUpdating("extra_recording_buffer_ms")}
      min={0}
      max={1000}
      step={50}
      label={t("settings.dictation.tail.title")}
      description={t("settings.dictation.tail.description")}
      descriptionMode={descriptionMode}
      grouped={grouped}
      formatValue={(v) => `${v} ms`}
    />
  );
};
