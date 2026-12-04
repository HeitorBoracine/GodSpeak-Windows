import React, { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Dialog } from "../../ui/Dialog";
import { Button } from "../../ui/Button";
import { Textarea } from "../../ui/Textarea";
import { useSettings } from "../../../hooks/useSettings";
import {
  appendRules,
  buildCorrectionRules,
  type CorrectionRule,
} from "./corrections";

interface Props {
  open: boolean;
  text: string;
  onOpenChange: (open: boolean) => void;
  onSaved: () => void;
}

/**
 * GodSpeak: "criar correção a partir deste texto". Você edita o texto como
 * deveria ter saído e o app vira as diferenças em regras de correção exata.
 */
export const CreateCorrectionDialog: React.FC<Props> = ({
  open,
  text,
  onOpenChange,
  onSaved,
}) => {
  const { t } = useTranslation();
  const { settings, updateSetting } = useSettings();
  const [corrected, setCorrected] = useState(text);
  const [removed, setRemoved] = useState<Set<string>>(new Set());
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (open) {
      setCorrected(text);
      setRemoved(new Set());
    }
  }, [open, text]);

  const rules = useMemo(
    () => buildCorrectionRules(text, corrected),
    [text, corrected],
  );
  const chosen: CorrectionRule[] = rules.filter(
    (rule) => !removed.has(rule.heard.toLowerCase()),
  );

  const save = async () => {
    setSaving(true);
    try {
      const { text: merged } = appendRules(
        settings?.text_replacements ?? "",
        chosen,
      );
      await updateSetting("text_replacements", merged);
      onSaved();
      onOpenChange(false);
    } finally {
      setSaving(false);
    }
  };

  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      title={t("settings.history.correction.title")}
      description={t("settings.history.correction.description")}
      closeLabel={t("common.close")}
      footer={
        <div className="flex justify-end gap-2">
          <Button variant="secondary" onClick={() => onOpenChange(false)}>
            {t("settings.history.correction.cancel")}
          </Button>
          <Button onClick={save} disabled={saving || chosen.length === 0}>
            {chosen.length === 0
              ? t("settings.history.correction.saveEmpty")
              : t("settings.history.correction.save", { count: chosen.length })}
          </Button>
        </div>
      }
    >
      <div className="flex flex-col gap-3 text-sm">
        <Textarea
          value={corrected}
          onChange={(e) => setCorrected(e.target.value)}
          rows={5}
          className="w-full select-text"
          aria-label={t("settings.history.correction.textLabel")}
        />
        <div>
          <p className="font-medium mb-1">
            {t("settings.history.correction.rulesTitle")}
          </p>
          {rules.length === 0 ? (
            <p className="text-ink-3">
              {t("settings.history.correction.noChanges")}
            </p>
          ) : (
            <ul className="flex flex-col gap-1">
              {rules.map((rule) => {
                const key = rule.heard.toLowerCase();
                const off = removed.has(key);
                return (
                  <li key={key} className="flex items-center gap-2">
                    <input
                      type="checkbox"
                      checked={!off}
                      onChange={() =>
                        setRemoved((prev) => {
                          const next = new Set(prev);
                          if (next.has(key)) next.delete(key);
                          else next.add(key);
                          return next;
                        })
                      }
                      aria-label={`${rule.heard} → ${rule.meant}`}
                    />
                    <span className={off ? "text-ink-3 line-through" : ""}>
                      <span className="text-ink-2">{rule.heard}</span>
                      {" → "}
                      <span className="font-semibold text-logo-primary">
                        {rule.meant}
                      </span>
                    </span>
                  </li>
                );
              })}
            </ul>
          )}
        </div>
      </div>
    </Dialog>
  );
};
