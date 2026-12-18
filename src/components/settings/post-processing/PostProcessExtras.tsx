import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { commands } from "@/bindings";
import { Dropdown, SettingContainer } from "@/components/ui";
import { ToggleSwitch } from "@/components/ui/ToggleSwitch";
import { Button } from "../../ui/Button";
import { Input } from "../../ui/Input";
import { useSettings } from "../../../hooks/useSettings";
import { formatBackendMessage } from "@/lib/backendMessage";

/** GodSpeak: teste da conta da limpeza e regra "em quais programas a limpeza vale". */
export const PostProcessExtras: React.FC = () => {
  const { t } = useTranslation();
  const { settings, updateSetting, isUpdating } = useSettings();
  const [testing, setTesting] = useState(false);
  const [result, setResult] = useState<{ ok: boolean; text: string } | null>(
    null,
  );
  const [running, setRunning] = useState<string[]>([]);
  const [manual, setManual] = useState("");
  if (!settings) return null;

  const mode = settings.post_process_app_mode ?? "all";
  const apps = settings.post_process_apps ?? [];

  const runTest = async () => {
    setTesting(true);
    setResult(null);
    const r = await commands.testPostProcessAccount();
    setResult(
      r.status === "ok"
        ? { ok: true, text: formatBackendMessage(t, r.data) }
        : { ok: false, text: formatBackendMessage(t, r.error) },
    );
    setTesting(false);
  };

  const addApp = (exe: string) => {
    const name = exe.trim();
    if (!name || apps.some((a) => a.toLowerCase() === name.toLowerCase()))
      return;
    updateSetting("post_process_apps", [...apps, name]);
  };

  return (
    <>
      <div className="px-4 py-2 flex items-center gap-3">
        <Button variant="primary-soft" onClick={runTest} disabled={testing}>
          {testing
            ? t("settings.cloud.testing")
            : t("settings.postProcessing.test")}
        </Button>
        {result && (
          <span
            className={`text-xs ${result.ok ? "text-green-600" : "text-red-500"}`}
          >
            {result.text}
          </span>
        )}
      </div>

      <ToggleSwitch
        checked={settings.post_process_fallback ?? true}
        onChange={(value) => updateSetting("post_process_fallback", value)}
        isUpdating={isUpdating("post_process_fallback")}
        label={t("settings.postProcessing.fallback.title")}
        description={t("settings.postProcessing.fallback.description")}
        descriptionMode="tooltip"
        grouped={true}
      />

      <SettingContainer
        title={t("settings.postProcessing.apps.title")}
        description={t("settings.postProcessing.apps.description")}
        descriptionMode="tooltip"
        layout="horizontal"
        grouped={true}
      >
        <Dropdown
          selectedValue={mode}
          onSelect={(value) =>
            updateSetting(
              "post_process_app_mode",
              value as "all" | "only" | "except",
            )
          }
          options={[
            { value: "all", label: t("settings.postProcessing.apps.all") },
            { value: "only", label: t("settings.postProcessing.apps.only") },
            {
              value: "except",
              label: t("settings.postProcessing.apps.except"),
            },
          ]}
        />
      </SettingContainer>

      {mode !== "all" && (
        <div className="px-4 pb-2 space-y-2">
          <div className="flex flex-wrap gap-2">
            {apps.length === 0 && (
              <span className="text-xs opacity-70">
                {t("settings.postProcessing.apps.none")}
              </span>
            )}
            {apps.map((app) => (
              <span
                key={app}
                className="inline-flex items-center gap-1 px-2 py-1 text-xs rounded-md border border-line bg-wash"
              >
                {app}
                <button
                  type="button"
                  aria-label={t("settings.postProcessing.apps.remove")}
                  className="opacity-60 hover:opacity-100"
                  onClick={() =>
                    updateSetting(
                      "post_process_apps",
                      apps.filter((a) => a !== app),
                    )
                  }
                >
                  ×
                </button>
              </span>
            ))}
          </div>
          <div className="flex items-center gap-2">
            <Dropdown
              selectedValue={null}
              placeholder={t("settings.postProcessing.apps.pick")}
              onOpen={async () => setRunning(await commands.listRunningApps())}
              onSelect={addApp}
              options={running
                .filter(
                  (r) => !apps.some((a) => a.toLowerCase() === r.toLowerCase()),
                )
                .map((r) => ({ value: r, label: r }))}
            />
            <Input
              type="text"
              value={manual}
              onChange={(e) => setManual(e.target.value)}
              placeholder={t("settings.postProcessing.apps.manual")}
              variant="compact"
              className="min-w-[180px]"
            />
            <Button
              variant="secondary"
              size="sm"
              onClick={() => {
                addApp(manual);
                setManual("");
              }}
            >
              {t("settings.postProcessing.apps.add")}
            </Button>
          </div>
        </div>
      )}
    </>
  );
};
