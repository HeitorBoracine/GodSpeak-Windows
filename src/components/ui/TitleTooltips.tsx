import React, { useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { prefersReducedMotion } from "@/lib/utils/motion";

const DELAY = 380;
const EDGE = 8;
const GAP = 8;
// Botões só com ícone também dão dica: o texto vem do `aria-label`.
const SELECTOR =
  "[title],[data-gs-title],button[aria-label],[role=button][aria-label]";

const normalize = (text: string) =>
  text.replace(/\s+/g, " ").trim().toLowerCase();

const isCut = (el: HTMLElement) =>
  el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1;

/** O texto do elemento (ou de algo dentro dele) está cortado por reticências ou limite de linhas? */
const hasCutText = (el: HTMLElement): boolean => {
  if (isCut(el)) return true;
  for (const child of Array.from(el.querySelectorAll<HTMLElement>("*"))) {
    const overflow = getComputedStyle(child).overflow;
    if (overflow !== "visible" && isCut(child)) return true;
  }
  return false;
};

/**
 * Dica só quando acrescenta algo: ícones sem texto e textos cortados. Se o
 * elemento já mostra o mesmo texto da dica, ela só repete o que está na tela.
 */
const worthShowing = (el: HTMLElement, title: string): boolean => {
  const visible = normalize(el.innerText || el.textContent || "");
  if (visible === "") return true;
  if (visible.includes(normalize(title))) return hasCutText(el);
  return true;
};

interface Shown {
  text: string;
  rect: DOMRect;
  /** Numa linha só, sem quebrar (`data-gs-nowrap` no elemento). */
  nowrap: boolean;
}

/**
 * GodSpeak: troca a dica nativa do Windows (o atributo `title` de qualquer
 * elemento) pela dica do app, com o mesmo visual do componente `Tooltip`.
 * Fica uma só vez no topo do app e vale para todos os elementos com `title`,
 * inclusive os que forem criados no futuro.
 *
 * Enquanto o mouse está em cima, o `title` sai do elemento (para o Windows não
 * mostrar a dica dele) e volta quando o mouse sai.
 */
export const TitleTooltips: React.FC = () => {
  const tipRef = useRef<HTMLDivElement>(null);
  const [shown, setShown] = useState<Shown | null>(null);
  const [place, setPlace] = useState<{
    top: number;
    left: number;
    arrow: number;
    below: boolean;
  } | null>(null);

  useEffect(() => {
    // Elemento sob o mouse que dá a dica (o mais próximo cuja dica vale a pena).
    let current: HTMLElement | null = null;
    // Todos os `title` retirados enquanto o mouse está em cima (o do elemento e
    // os dos pais), para o Windows não mostrar a dica nativa de nenhum deles.
    let held: { el: HTMLElement; text: string; fromAria: boolean }[] = [];
    // O elemento mais fundo sob o mouse que tem (ou tinha) `title`.
    let deepest: HTMLElement | null = null;
    let timer = 0;
    let lastHidden = 0;
    let visible = false;

    const restore = () => {
      for (const { el, text, fromAria } of held) {
        if (!fromAria && !el.hasAttribute("title"))
          el.setAttribute("title", text);
        el.removeAttribute("data-gs-title");
      }
      held = [];
      deepest = null;
    };

    const hide = () => {
      window.clearTimeout(timer);
      restore();
      if (visible) lastHidden = Date.now();
      visible = false;
      current = null;
      setShown(null);
      setPlace(null);
    };

    // Esconde a dica (clique, tecla, rolagem) mas mantém os `title` retirados:
    // o mouse continua em cima e o Windows não deve mostrar a dica dele.
    const dismiss = () => {
      window.clearTimeout(timer);
      if (visible) lastHidden = Date.now();
      visible = false;
      setShown(null);
      setPlace(null);
    };

    const show = (el: HTMLElement, text: string) => {
      visible = true;
      setShown({
        text,
        rect: el.getBoundingClientRect(),
        nowrap: el.hasAttribute("data-gs-nowrap"),
      });
    };

    const onOver = (event: PointerEvent) => {
      if (event.pointerType !== "mouse") return;
      const target = (event.target as Element | null)?.closest?.(
        SELECTOR,
      ) as HTMLElement | null;
      // Ainda dentro do mesmo elemento (ou dentro de algo que já está retido).
      if (target && target === deepest) return;
      hide();
      if (!target) return;
      let chosen: { el: HTMLElement; text: string } | null = null;
      for (
        let el: HTMLElement | null = target;
        el;
        el = el.parentElement?.closest<HTMLElement>(SELECTOR) ?? null
      ) {
        let raw =
          el.getAttribute("title") ?? el.getAttribute("data-gs-title") ?? "";
        // Sem `title`: usa o `aria-label`, mas só em botões sem texto visível.
        const fromAria =
          !el.hasAttribute("title") &&
          !el.hasAttribute("data-gs-title") &&
          el.hasAttribute("aria-label");
        if (fromAria) {
          const hasText = (el.innerText || el.textContent || "").trim() !== "";
          raw = hasText ? "" : (el.getAttribute("aria-label") ?? "");
        }
        held.push({ el, text: raw, fromAria });
        el.setAttribute("data-gs-title", raw);
        el.removeAttribute("title");
        const text = raw.trim();
        if (!chosen && text && worthShowing(el, text)) chosen = { el, text };
      }
      deepest = target;
      if (!chosen) return;
      current = chosen.el;
      const { el, text } = chosen;
      if (Date.now() - lastHidden < 600) show(el, text);
      else timer = window.setTimeout(() => show(el, text), DELAY);
    };

    const onLeaveWindow = (event: MouseEvent) => {
      if (!event.relatedTarget) hide();
    };

    document.addEventListener("pointerover", onOver, true);
    document.addEventListener("pointerdown", dismiss, true);
    document.addEventListener("keydown", dismiss, true);
    document.addEventListener("mouseout", onLeaveWindow, true);
    window.addEventListener("scroll", dismiss, true);
    window.addEventListener("blur", hide);
    return () => {
      hide();
      document.removeEventListener("pointerover", onOver, true);
      document.removeEventListener("pointerdown", dismiss, true);
      document.removeEventListener("keydown", dismiss, true);
      document.removeEventListener("mouseout", onLeaveWindow, true);
      window.removeEventListener("scroll", dismiss, true);
      window.removeEventListener("blur", hide);
    };
  }, []);

  useLayoutEffect(() => {
    const tip = tipRef.current;
    if (!shown || !tip) return;
    const a = shown.rect;
    const w = tip.offsetWidth;
    const h = tip.offsetHeight;
    const roomAbove = a.top - GAP - h >= EDGE;
    const below = !roomAbove;
    const center = a.left + a.width / 2;
    const left = Math.min(
      Math.max(center - w / 2, EDGE),
      window.innerWidth - w - EDGE,
    );
    setPlace({
      top: below ? a.bottom + GAP : a.top - GAP - h,
      left,
      arrow: Math.min(Math.max(center - left, 12), Math.max(w - 12, 12)),
      below,
    });
    if (!prefersReducedMotion())
      tip.animate(
        [
          { opacity: 0, translate: `0 ${below ? -3 : 3}px` },
          { opacity: 1, translate: "0 0" },
        ],
        { duration: 160, easing: "cubic-bezier(0.22, 1, 0.36, 1)" },
      );
  }, [shown]);

  if (!shown) return null;

  return createPortal(
    <div
      ref={tipRef}
      role="tooltip"
      style={{
        top: place?.top ?? -9999,
        left: place?.left ?? -9999,
        visibility: place ? "visible" : "hidden",
      }}
      className={`pointer-events-none fixed z-[9999] w-max rounded-[9px] ${shown.nowrap ? "whitespace-nowrap" : "max-w-[248px] whitespace-pre-line"} bg-plum px-[11px] py-[7px] text-start font-ui text-label leading-[17px] text-background shadow-[0_8px_24px_-10px_rgba(0,0,0,0.45)]`}
    >
      <span className="block">{shown.text}</span>
      <span
        aria-hidden="true"
        style={{ left: place?.arrow ?? 0 }}
        className={`absolute size-[8px] -translate-x-1/2 rotate-45 rounded-[1.5px] bg-plum ${
          place?.below ? "-top-[3.5px]" : "-bottom-[3.5px]"
        }`}
      />
    </div>,
    document.body,
  );
};

export default TitleTooltips;
