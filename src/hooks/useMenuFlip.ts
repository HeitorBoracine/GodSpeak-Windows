import { useLayoutEffect, useState } from "react";
import type { RefObject } from "react";

const EDGE_GAP = 8;

/** The nearest ancestor that clips (or scrolls) its content vertically. */
const clippingAncestor = (from: HTMLElement | null): HTMLElement | null => {
  for (let el = from?.parentElement; el; el = el.parentElement) {
    const overflowY = getComputedStyle(el).overflowY;
    if (overflowY !== "visible") return el;
  }
  return null;
};

/**
 * Where a menu should open so it is not cut off: below its anchor when it
 * fits, above it when it doesn't (and there is more room up there). `menuRef`
 * is the menu element, positioned inside the anchor (its parent). Measured
 * before paint when `open` turns true, and again if the window is resized.
 *
 * `maxHeight` is set only when neither side has room for the whole menu, so
 * it scrolls inside the space available instead of being clipped.
 */
export function useMenuFlip(
  open: boolean,
  menuRef: RefObject<HTMLElement | null>,
) {
  const [flip, setFlip] = useState<{ up: boolean; maxHeight?: number }>({
    up: false,
  });

  useLayoutEffect(() => {
    if (!open) {
      setFlip({ up: false });
      return;
    }

    const measure = () => {
      const menu = menuRef.current;
      const anchor = menu?.parentElement;
      if (!menu || !anchor) return;

      const anchorBox = anchor.getBoundingClientRect();
      const clip = clippingAncestor(anchor)?.getBoundingClientRect();
      const top = Math.max(0, clip?.top ?? 0);
      const bottom = Math.min(window.innerHeight, clip?.bottom ?? Infinity);

      // The menu's natural height, whichever way it currently opens.
      const previous = menu.style.maxHeight;
      menu.style.maxHeight = "";
      const needed = menu.offsetHeight + 4; // + the gap to the anchor
      menu.style.maxHeight = previous;

      const below = bottom - anchorBox.bottom - EDGE_GAP;
      const above = anchorBox.top - top - EDGE_GAP;
      const up = needed > below && above > below;
      const room = up ? above : below;

      setFlip((current) => {
        const maxHeight = needed > room ? Math.max(room, 96) : undefined;
        return current.up === up && current.maxHeight === maxHeight
          ? current
          : { up, maxHeight };
      });
    };

    measure();
    window.addEventListener("resize", measure);
    return () => window.removeEventListener("resize", measure);
  }, [open, menuRef]);

  return flip;
}
