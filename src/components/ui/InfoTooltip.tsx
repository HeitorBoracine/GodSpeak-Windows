import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { Dialog } from "./Dialog";
import { Button } from "./Button";

interface InfoTooltipProps {
  title?: React.ReactNode;
  text: React.ReactNode;
  placement?: "above" | "below";
}

/**
 * GodSpeak: um "?" ao lado da opção. A explicação completa só aparece numa janela, ao clicar,
 * com os parágrafos (separados por linha em branco) bem espaçados.
 */
export const InfoTooltip: React.FC<InfoTooltipProps> = ({ title, text }) => {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const paragraphs =
    typeof text === "string"
      ? text
          .split(/\n\s*\n/)
          .map((p) => p.trim())
          .filter(Boolean)
      : [text];

  return (
    <>
      <button
        type="button"
        aria-label={t("help.open")}
        onClick={() => setOpen(true)}
        className="grid place-items-center w-[18px] h-[18px] rounded-full border border-current text-[11px] leading-none font-semibold text-ink-3 transition-colors duration-200 hover:text-logo-primary cursor-pointer"
      >
        ?
      </button>
      <Dialog
        open={open}
        onOpenChange={setOpen}
        title={title ?? t("help.title")}
        closeLabel={t("help.gotIt")}
        footer={
          <Button variant="primary-soft" onClick={() => setOpen(false)}>
            {t("help.gotIt")}
          </Button>
        }
      >
        <div className="space-y-3 text-sm leading-relaxed">
          {paragraphs.map((p, i) => (
            <p key={i} className="whitespace-pre-line">
              {p}
            </p>
          ))}
        </div>
      </Dialog>
    </>
  );
};
