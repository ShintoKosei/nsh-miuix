import { setLocale, t } from "nsh/i18n";

/**
 * Registry of bundled gallery languages.
 * Adding a new language only requires dropping `<code >.json` in `gallery/locales/`
 * and appending one entry below.
 */
export const SUPPORTED_LANGUAGES = [
  { code: "en", label: "English" },
  { code: "zh-CN", label: "简体中文" },
] as const;

export type SupportedLocale = (typeof SUPPORTED_LANGUAGES)[number]["code"];

/** Startup default locale is explicitly locked to English across all OS host locales. */
export const DEFAULT_LOCALE: SupportedLocale = "en";

export function applyLocale(code: SupportedLocale): void {
  setLocale(code);
}

export { t };
