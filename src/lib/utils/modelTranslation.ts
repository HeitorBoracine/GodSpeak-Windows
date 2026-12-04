import type { TFunction } from "i18next";
import type { ModelInfo } from "@/bindings";

/**
 * Get the translated name for a model
 * @param model - The model info object
 * @param t - The translation function from useTranslation
 * @returns The translated model name, or the original name if no translation exists
 */
export function getTranslatedModelName(model: ModelInfo, t: TFunction): string {
  const translationKey = `onboarding.models.${model.id}.name`;
  const translated = t(translationKey, { defaultValue: "" });
  return translated !== "" ? translated : model.name;
}

/**
 * Get the translated description for a model
 * @param model - The model info object
 * @param t - The translation function from useTranslation
 * @returns The translated model description, or the original description if no translation exists
 */
export function getTranslatedModelDescription(
  model: ModelInfo,
  t: TFunction,
): string {
  // Custom models use a generic translation key
  if (model.is_custom) {
    return t("onboarding.customModelDescription");
  }
  // Descrições do catálogo: a tabela é indexada pelo texto em inglês, porque o
  // id do modelo muda com a variante baixada (repositório/arquivo).
  const catalogTexts = t("modelDescriptions", {
    returnObjects: true,
    defaultValue: {},
  }) as unknown;
  if (catalogTexts && typeof catalogTexts === "object") {
    const fromCatalog = (catalogTexts as Record<string, unknown>)[
      model.description
    ];
    if (typeof fromCatalog === "string" && fromCatalog !== "") {
      return fromCatalog;
    }
  }
  const translationKey = `onboarding.models.${model.id}.description`;
  const translated = t(translationKey, { defaultValue: "" });
  if (translated !== "") return translated;
  // Modelo achado no cache do Hugging Face: o texto vem pronto do backend.
  const cachePrefix = "From Hugging Face cache: ";
  if (model.description.startsWith(cachePrefix)) {
    return t("modelDescriptionFromHfCache", {
      repo: model.description.slice(cachePrefix.length),
    });
  }
  return model.description;
}
