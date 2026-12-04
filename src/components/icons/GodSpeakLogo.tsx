import React from "react";

/** Nome da marca em duas partes (não é texto traduzível). */
const BRAND = ["God", "Speak"] as const;

interface GodSpeakLogoProps {
  width?: number | string;
  className?: string;
}

/** Marca do GodSpeak: um microfone simples e o nome, em azul. */
const GodSpeakLogo: React.FC<GodSpeakLogoProps> = ({ width = 120, className = "" }) => (
  <div
    className={`flex items-center justify-center gap-2 select-none ${className}`}
    style={{ width }}
    aria-label="GodSpeak"
  >
    <svg viewBox="0 0 24 24" className="w-6 h-6 shrink-0 text-logo-primary" aria-hidden="true">
      <path
        fill="currentColor"
        d="M12 14c1.66 0 3-1.34 3-3V5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3zm5-3c0 2.76-2.24 5-5 5s-5-2.24-5-5H5c0 3.53 2.61 6.43 6 6.92V21h2v-3.08c3.39-.49 6-3.39 6-6.92h-2z"
      />
    </svg>
    <span className="text-lg font-bold tracking-tight text-text">
      {BRAND[0]}
      <span className="text-logo-primary">{BRAND[1]}</span>
    </span>
  </div>
);

export default GodSpeakLogo;
