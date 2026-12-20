import enPack from '../../../packs/lang/en.json';
import guPack from '../../../packs/lang/gu.json';
import hiPack from '../../../packs/lang/hi.json';
import mrPack from '../../../packs/lang/mr.json';

export type LangCode = 'en' | 'hi' | 'mr' | 'gu';

export type TranslationKey = keyof typeof enPack.strings;

export const LANGUAGE_OPTIONS: { code: LangCode; label: string }[] = [
  { code: 'en', label: 'English' },
  { code: 'hi', label: 'हिन्दी' },
  { code: 'mr', label: 'मराठी' },
  { code: 'gu', label: 'ગુજરાતી' },
];

const PACKS: Record<LangCode, Record<string, string>> = {
  en: enPack.strings,
  hi: hiPack.strings,
  mr: mrPack.strings,
  gu: guPack.strings,
};

export function t(lang: LangCode, key: TranslationKey): string {
  return PACKS[lang][key] ?? enPack.strings[key] ?? key;
}
