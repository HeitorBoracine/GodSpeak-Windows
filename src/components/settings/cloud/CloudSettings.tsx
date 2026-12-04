import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { commands } from "@/bindings";
import { Dropdown, SettingContainer, SettingsGroup } from "@/components/ui";
import { Button } from "../../ui/Button";
import { Input } from "../../ui/Input";
import { ToggleSwitch } from "../../ui/ToggleSwitch";
import { useSettings } from "../../../hooks/useSettings";
import { formatBackendMessage } from "@/lib/backendMessage";
import { PostProcessingToggle } from "../PostProcessingToggle";
import {
  PostProcessingSettingsApi,
  PostProcessingSettingsPrompts,
} from "../post-processing/PostProcessingSettings";
import { PostProcessExtras } from "../post-processing/PostProcessExtras";

/** Provedores que sabem transcrever áudio pelo padrão da OpenAI (`/audio/transcriptions`). */
const STT_PROVIDERS = ["groq", "openai", "custom"];

type TestResult = { ok: boolean; text: string } | null;

/** Motor de voz: no computador ou na nuvem (fica em Ditado, como no Android). */
export const EngineSelectRow: React.FC = () => {
  const { t } = useTranslation();
  const { settings, updateSetting } = useSettings();
  if (!settings) return null;
  const engine = settings.transcription_engine ?? "local";
  return (
    <SettingContainer
      title={t("settings.cloud.engine.label")}
      description={t("settings.cloud.engine.description")}
      descriptionMode="tooltip"
      layout="horizontal"
      grouped={true}
    >
      <Dropdown
        selectedValue={engine}
        onSelect={(value) =>
          updateSetting("transcription_engine", value as "local" | "cloud")
        }
        options={[
          { value: "local", label: t("settings.cloud.engine.local") },
          { value: "cloud", label: t("settings.cloud.engine.cloud") },
        ]}
      />
    </SettingContainer>
  );
};

/** "Testar transcrição na nuvem": manda 1 s de silêncio e mostra se a API respondeu. */
export const CloudSttTest: React.FC<{ accountLabel?: boolean }> = ({
  accountLabel = false,
}) => {
  const { t } = useTranslation();
  const [testing, setTesting] = useState(false);
  const [result, setResult] = useState<TestResult>(null);

  const runTest = async () => {
    setTesting(true);
    setResult(null);
    const r = await commands.testCloudTranscription();
    setResult(
      r.status === "ok"
        ? { ok: true, text: formatBackendMessage(t, r.data) }
        : { ok: false, text: formatBackendMessage(t, r.error) },
    );
    setTesting(false);
  };

  return (
    <div className="px-4 py-2 flex items-center gap-3">
      <Button variant="primary-soft" onClick={runTest} disabled={testing}>
        {testing
          ? t("settings.cloud.testing")
          : t(
              accountLabel
                ? "settings.cloud.testAccount"
                : "settings.cloud.test",
            )}
      </Button>
      {result && (
        <span
          className={`text-xs ${result.ok ? "text-green-600" : "text-red-500"}`}
        >
          {result.text}
        </span>
      )}
    </div>
  );
};

/** Modelo de transcrição na nuvem (fica em Ditado, junto do motor de voz). */
export const CloudSttModelRow: React.FC = () => {
  const { t } = useTranslation();
  const {
    settings,
    updateSetting,
    fetchPostProcessModels,
    postProcessModelOptions,
  } = useSettings();
  const [loadingModels, setLoadingModels] = useState(false);
  const [modelsError, setModelsError] = useState<string | null>(null);
  const providerId = settings?.cloud_stt_provider_id ?? "groq";
  const modelFromSettings = settings?.cloud_stt_models?.[providerId] ?? "";
  const [model, setModel] = useState(modelFromSettings);
  React.useEffect(
    () => setModel(modelFromSettings),
    [providerId, modelFromSettings],
  );
  if (!settings) return null;
  const options = postProcessModelOptions[providerId] ?? [];

  const saveModel = (value: string) =>
    updateSetting("cloud_stt_models", {
      ...(settings.cloud_stt_models ?? {}),
      [providerId]: value,
    });

  const refreshModels = async () => {
    setLoadingModels(true);
    setModelsError(null);
    try {
      const list = await fetchPostProcessModels(providerId);
      if (!list.length) setModelsError(t("settings.cloud.noModels"));
    } catch (e) {
      setModelsError(formatBackendMessage(t, e));
    }
    setLoadingModels(false);
  };

  return (
    <>
      <SettingContainer
        title={t("settings.cloud.account.model")}
        description={t("settings.cloud.account.modelDescription")}
        descriptionMode="tooltip"
        layout="horizontal"
        grouped={true}
      >
        <div className="flex items-center gap-2 flex-1">
          <Input
            type="text"
            list={`stt-models-${providerId}`}
            value={model}
            onChange={(e) => setModel(e.target.value)}
            onBlur={() => saveModel(model)}
            variant="compact"
            className="flex-1 min-w-[240px]"
          />
          <datalist id={`stt-models-${providerId}`}>
            {options.map((m) => (
              <option key={m} value={m} />
            ))}
          </datalist>
          <Button
            variant="secondary"
            size="sm"
            onClick={refreshModels}
            disabled={loadingModels}
          >
            {loadingModels
              ? t("settings.cloud.loadingModels")
              : t("settings.cloud.refreshModels")}
          </Button>
        </div>
      </SettingContainer>
      {modelsError && (
        <div className="px-4 pb-2 text-xs text-red-500">{modelsError}</div>
      )}
    </>
  );
};

/** Aba "IA e nuvem" (como no Android): conta da transcrição e limpeza com IA. */
export const CloudSettings: React.FC = () => {
  const { t } = useTranslation();
  const {
    settings,
    updateSetting,
    isUpdating,
    updatePostProcessApiKey,
    updatePostProcessBaseUrl,
  } = useSettings();

  const providerId = settings?.cloud_stt_provider_id ?? "groq";
  const keyFromSettings =
    (settings?.post_process_api_keys as Record<string, string> | undefined)?.[
      providerId
    ] ?? "";
  const baseFromSettings =
    settings?.post_process_providers?.find((p) => p.id === providerId)
      ?.base_url ?? "";
  const [key, setKey] = useState(keyFromSettings);
  const [base, setBase] = useState(baseFromSettings);
  // Troca de provedor: mostra os dados dele.
  React.useEffect(() => setKey(keyFromSettings), [providerId, keyFromSettings]);
  React.useEffect(
    () => setBase(baseFromSettings),
    [providerId, baseFromSettings],
  );

  if (!settings) return null;
  const providers = (settings.post_process_providers ?? []).filter((p) =>
    STT_PROVIDERS.includes(p.id),
  );
  const isCustom = providerId === "custom";
  const cleanupOn = settings.post_process_enabled ?? false;
  const sameAccount = settings.post_process_same_account ?? true;

  return (
    <div className="max-w-3xl w-full mx-auto space-y-6">
      <SettingsGroup
        title={t("settings.cloud.account.title")}
        description={t("settings.cloud.account.description")}
      >
        <SettingContainer
          title={t("settings.cloud.account.provider")}
          description={t("settings.cloud.account.providerDescription")}
          descriptionMode="tooltip"
          layout="horizontal"
          grouped={true}
        >
          <Dropdown
            selectedValue={providerId}
            onSelect={(value) => updateSetting("cloud_stt_provider_id", value)}
            options={providers.map((p) => ({ value: p.id, label: p.label }))}
          />
        </SettingContainer>

        {isCustom && (
          <SettingContainer
            title={t("settings.cloud.account.baseUrl")}
            description={t("settings.cloud.account.baseUrlDescription")}
            descriptionMode="tooltip"
            layout="horizontal"
            grouped={true}
          >
            <Input
              type="text"
              value={base}
              onChange={(e) => setBase(e.target.value)}
              onBlur={() => updatePostProcessBaseUrl(providerId, base)}
              variant="compact"
              className="flex-1 min-w-[320px]"
            />
          </SettingContainer>
        )}

        <SettingContainer
          title={t("settings.cloud.account.apiKey")}
          description={t("settings.cloud.account.apiKeyDescription")}
          descriptionMode="tooltip"
          layout="horizontal"
          grouped={true}
        >
          <Input
            type="password"
            value={key}
            onChange={(e) => setKey(e.target.value)}
            onBlur={() => updatePostProcessApiKey(providerId, key)}
            variant="compact"
            className="flex-1 min-w-[320px]"
          />
        </SettingContainer>

        <CloudSttTest accountLabel />
      </SettingsGroup>

      <SettingsGroup title={t("settings.cloud.cleanup.title")}>
        <PostProcessingToggle descriptionMode="tooltip" grouped={true} />
        {cleanupOn && (
          <>
            <ToggleSwitch
              checked={sameAccount}
              onChange={(value) =>
                updateSetting("post_process_same_account", value)
              }
              isUpdating={isUpdating("post_process_same_account")}
              label={t("settings.cloud.cleanup.sameAccount.title")}
              description={t("settings.cloud.cleanup.sameAccount.description")}
              descriptionMode="tooltip"
              grouped={true}
            />
            <PostProcessingSettingsApi sameAccount={sameAccount} />
            <PostProcessExtras />
          </>
        )}
      </SettingsGroup>

      {cleanupOn && (
        <SettingsGroup title={t("settings.cloud.cleanup.instructions")}>
          <PostProcessingSettingsPrompts />
        </SettingsGroup>
      )}
    </div>
  );
};
