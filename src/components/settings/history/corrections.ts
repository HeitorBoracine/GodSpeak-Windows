/**
 * GodSpeak: transforma "o que o app escreveu" + "o que você quis dizer" em
 * regras de correção exata (`ouvido -> certo`), uma por trecho que mudou.
 */

export interface CorrectionRule {
  heard: string;
  meant: string;
}

const EDGE_PUNCTUATION = /[.,;:!?…]/;

const tokenize = (text: string): string[] =>
  text.split(/\s+/).filter((token) => token.length > 0);

/** Menor subsequência comum entre dois vetores de palavras (tabela clássica). */
const commonTable = (a: string[], b: string[]): number[][] => {
  const table = Array.from({ length: a.length + 1 }, () =>
    new Array<number>(b.length + 1).fill(0),
  );
  for (let i = a.length - 1; i >= 0; i--) {
    for (let j = b.length - 1; j >= 0; j--) {
      table[i][j] =
        a[i] === b[j]
          ? table[i + 1][j + 1] + 1
          : Math.max(table[i + 1][j], table[i][j + 1]);
    }
  }
  return table;
};

interface Hunk {
  start: number; // posição no texto original
  heard: string[];
  meant: string[];
}

const diffHunks = (a: string[], b: string[]): Hunk[] => {
  const table = commonTable(a, b);
  const hunks: Hunk[] = [];
  let i = 0;
  let j = 0;
  let current: Hunk | null = null;
  const flush = () => {
    if (current) hunks.push(current);
    current = null;
  };
  while (i < a.length || j < b.length) {
    if (i < a.length && j < b.length && a[i] === b[j]) {
      flush();
      i++;
      j++;
    } else if (
      j < b.length &&
      (i === a.length || table[i][j + 1] >= table[i + 1][j])
    ) {
      current ??= { start: i, heard: [], meant: [] };
      current.meant.push(b[j++]);
    } else {
      current ??= { start: i, heard: [], meant: [] };
      current.heard.push(a[i++]);
    }
  }
  flush();
  return hunks;
};

/** Tira a pontuação final igual dos dois lados ("Cloud code." / "Claude Code."). */
const stripSharedTail = (heard: string, meant: string): [string, string] => {
  while (
    heard.length > 1 &&
    meant.length > 1 &&
    heard[heard.length - 1] === meant[meant.length - 1] &&
    EDGE_PUNCTUATION.test(heard[heard.length - 1])
  ) {
    heard = heard.slice(0, -1);
    meant = meant.slice(0, -1);
  }
  return [heard, meant];
};

/**
 * Compara o texto original com o texto corrigido e devolve as regras. Quando só
 * entrou ou só saiu texto, junta a palavra vizinha para a regra ter o que procurar.
 */
export const buildCorrectionRules = (
  original: string,
  corrected: string,
): CorrectionRule[] => {
  const a = tokenize(original);
  const b = tokenize(corrected);
  const rules: CorrectionRule[] = [];
  const seen = new Set<string>();
  for (const hunk of diffHunks(a, b)) {
    const heard = [...hunk.heard];
    const meant = [...hunk.meant];
    if (heard.length === 0 || meant.length === 0) {
      if (hunk.start > 0) {
        heard.unshift(a[hunk.start - 1]);
        meant.unshift(a[hunk.start - 1]);
      } else if (a.length > hunk.start + heard.length) {
        const next = a[hunk.start + heard.length];
        heard.push(next);
        meant.push(next);
      }
    }
    if (heard.length === 0 || meant.length === 0) continue;
    const [h, m] = stripSharedTail(heard.join(" "), meant.join(" "));
    if (!h || !m || h === m) continue;
    // "->" e "=>" separam as partes da regra: um trecho com eles não cabe.
    if (/->|=>/.test(h) || /->|=>/.test(m)) continue;
    const key = h.toLowerCase();
    if (seen.has(key)) continue;
    seen.add(key);
    rules.push({ heard: h, meant: m });
  }
  return rules;
};

export const formatRule = (rule: CorrectionRule): string =>
  `${rule.heard} -> ${rule.meant}`;

/** Acrescenta as regras novas ao texto das regras, sem repetir as que já existem. */
export const appendRules = (
  existing: string,
  rules: CorrectionRule[],
): { text: string; added: number } => {
  const known = new Set(
    existing
      .split(/\r?\n/)
      .map((line) =>
        line
          .split(/->|=>|=/)[0]
          ?.trim()
          .toLowerCase(),
      )
      .filter(Boolean),
  );
  const fresh = rules.filter((rule) => !known.has(rule.heard.toLowerCase()));
  if (fresh.length === 0) return { text: existing, added: 0 };
  const base = existing.trimEnd();
  const lines = fresh.map(formatRule).join("\n");
  return { text: base ? `${base}\n${lines}` : lines, added: fresh.length };
};
