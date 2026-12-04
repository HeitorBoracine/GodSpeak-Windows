import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { ChevronDown } from "lucide-react";
import { useModelStore } from "@/stores/modelStore";
import { getTranslatedModelName } from "@/lib/utils/modelTranslation";
import { SettingsGroup } from "../../ui/SettingsGroup";
import { useSettings } from "../../../hooks/useSettings";
import { ModelsSettings } from "../models/ModelsSettings";
import {
  CloudSttModelRow,
  CloudSttTest,
  EngineSelectRow,
} from "../cloud/CloudSettings";
import { ModelUnloadTimeoutSetting } from "../ModelUnloadTimeout";
import { AccelerationSelector } from "../AccelerationSelector";
import { LanguageDetection } from "../LanguageDetection";
import { RecordingTail } from "../RecordingTail";
import { ModelSettingsCard } from "../general/ModelSettingsCard";
import { PreferredLanguages } from "../PreferredLanguages";
import { ChineseScriptSetting } from "../ChineseScript";
import { VoiceActivityDetection } from "../VoiceActivityDetection";
import { MuteWhileRecording } from "../MuteWhileRecording";
import { AudioFeedback } from "../AudioFeedback";
import { VolumeSlider } from "../VolumeSlider";
import { OutputDeviceSelector } from "../OutputDeviceSelector";
import { MicrophoneSelector } from "../MicrophoneSelector";
import { ChannelSelector } from "../ChannelSelector";
import { isChinese } from "@/lib/utils/languageSuggestions";

const LANGUAGE_SECTION_ID = "speech-language";

/**
 * Aba "Ditado", na mesma ordem da do Android: motor de voz (com a lista de
 * modelos), idioma da fala e gravação e áudio. O atalho, que no Android é o
 * botão flutuante, fica na aba "Atalho".
 */
export const DictationSettings: React.FC = () => {
  const { t } = useTranslation();
  const { settings, getSetting, audioFeedbackEnabled } = useSettings();
  // A lista de modelos fica fechada: quem só quer rolar a página não esbarra nela.
  const [showModels, setShowModels] = useState(false);
  const { currentModel, models } = useModelStore();
  const currentModelInfo = models.find((m) => m.id === currentModel);
  if (!settings) return null;
  const engine = settings.transcription_engine ?? "local";
  // Só para quem fala chinês, ou quem já escolheu uma escrita.
  const speaksChinese =
    (getSetting("spoken_languages") ?? []).some(isChinese) ||
    (getSetting("chinese_script") ?? "as_transcribed") !== "as_transcribed";

  const goToLanguages = () =>
    document
      .getElementById(LANGUAGE_SECTION_ID)
      ?.scrollIntoView({ behavior: "smooth", block: "start" });

  return (
    <div className="max-w-3xl w-full mx-auto space-y-6">
      <SettingsGroup title={t("settings.dictation.engine.title")}>
        <EngineSelectRow />
        {engine === "local" ? (
          <>
            <ModelUnloadTimeoutSetting
              descriptionMode="tooltip"
              grouped={true}
            />
            <AccelerationSelector descriptionMode="tooltip" grouped={true} />
          </>
        ) : (
          <>
            <CloudSttModelRow />
            <CloudSttTest />
          </>
        )}
      </SettingsGroup>

      {engine === "local" && (
        // Seção própria e bem visível, mas fechada: abre aqui mesmo, no lugar.
        <div className="space-y-2">
          <div className="px-4">
            <h2 className="text-xs font-medium text-ink-3 uppercase tracking-wide">
              {t("settings.dictation.model.title")}
            </h2>
          </div>
          <div className="overflow-hidden rounded-lg border border-line bg-background">
            <button
              type="button"
              onClick={() => setShowModels((open) => !open)}
              aria-expanded={showModels}
              className="flex w-full cursor-pointer items-center gap-3 px-4 py-3 text-start transition-colors hover:bg-wash focus:outline-none focus-visible:ring-1 focus-visible:ring-logo-primary"
            >
              <div className="min-w-0 flex-1">
                <p className="truncate text-sm font-medium">
                  {currentModelInfo
                    ? getTranslatedModelName(currentModelInfo, t)
                    : t("settings.dictation.model.none")}
                </p>
                <p className="text-xs text-ink-3">
                  {showModels
                    ? t("settings.dictation.model.hide")
                    : t("settings.dictation.model.choose")}
                </p>
              </div>
              <ChevronDown
                className={`size-5 shrink-0 text-ink-3 transition-transform ${showModels ? "rotate-180" : ""}`}
                aria-hidden="true"
              />
            </button>
            {showModels && (
              <div className="border-t border-line">
                {/* A tabela de modelos preenche a altura que recebe e rola por dentro. */}
                <div className="flex h-[560px] flex-col">
                  <ModelsSettings onChangeLanguages={goToLanguages} />
                </div>
              </div>
            )}
          </div>
        </div>
      )}

      <div id={LANGUAGE_SECTION_ID} className="space-y-6 scroll-mt-4">
        <SettingsGroup title={t("settings.languages.title")}>
          <PreferredLanguages descriptionMode="tooltip" grouped={true} />
          {engine === "local" && (
            <LanguageDetection descriptionMode="tooltip" grouped={true} />
          )}
          {speaksChinese && (
            <ChineseScriptSetting descriptionMode="tooltip" grouped={true} />
          )}
        </SettingsGroup>
        {engine === "local" && <ModelSettingsCard />}
      </div>

      <SettingsGroup title={t("settings.sound.title")}>
        <VoiceActivityDetection descriptionMode="tooltip" grouped={true} />
        <RecordingTail descriptionMode="tooltip" grouped={true} />
        <MuteWhileRecording descriptionMode="tooltip" grouped={true} />
        <AudioFeedback descriptionMode="tooltip" grouped={true} />
        <VolumeSlider disabled={!audioFeedbackEnabled} />
        <OutputDeviceSelector
          descriptionMode="tooltip"
          grouped={true}
          disabled={!audioFeedbackEnabled}
        />
        <MicrophoneSelector descriptionMode="tooltip" grouped={true} />
        <ChannelSelector descriptionMode="tooltip" grouped={true} />
      </SettingsGroup>
    </div>
  );
};
