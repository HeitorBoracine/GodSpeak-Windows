import type { TFunction } from "i18next";

/**
 * O backend devolve mensagens de conta como `@cloud.missingKey|Groq`: um código
 * e os argumentos. Aqui o código vira o texto no idioma do app. Qualquer outra
 * mensagem (por exemplo, o erro que o provedor devolveu) passa direto.
 */
export const formatBackendMessage = (t: TFunction, message: unknown): string => {
  const text = String(message ?? "");
  if (!text.startsWith("@")) return text;
  const [code, ...args] = text.slice(1).split("|");
  const params: Record<string, string> = {};
  args.forEach((arg, i) => {
    params[`arg${i}`] = arg;
  });
  return t(`errors.${code}`, { ...params, defaultValue: text });
};
