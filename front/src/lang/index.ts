import { en } from './en/index.ts'
import { fr } from './fr/index.ts'

/** What a code of the server says from the values of its sentence, as the server wrote them. `figure` writes a
 * measure for the language. Names and numbers of parts stay as they are. Null keeps the sentence of the server. */
export type Say = (...values: string[]) => string
export type Texts = Omit<typeof en, 'server'> & { server: Record<keyof typeof en.server, Say | null> }
export type Language = 'en' | 'fr'
type Phrase = { code: string; values: (string | Phrase)[] }

const dictionaries: Record<Language, Texts> = { en, fr }
export const languages = Object.keys(dictionaries) as Language[]
const storageKey = 'hydroflow-language'
const listeners = new Set<() => void>()
const numbers = new Map<string, Intl.NumberFormat>()
const ownMessages = new Map<string, (texts: Texts) => string>()
const phrases = new Map<string, Phrase>()
let language: Language = 'en'

/** The texts of the current language. Read them while rendering, never once for all. */
export const t = () => dictionaries[language]
export const currentLanguage = () => language
export const locale = () => language === 'fr' ? 'fr-FR' : 'en-GB'

export function subscribe(listener: () => void) {
  listeners.add(listener)
  return () => { listeners.delete(listener) }
}

export function setLanguage(next: Language) {
  language = next
  if (typeof document !== 'undefined') document.documentElement.lang = next
  listeners.forEach(listener => listener())
}

/** The person chose it. The browser keeps it when it can. */
export function chooseLanguage(next: Language) {
  try { localStorage.setItem(storageKey, next) } catch { /* A browser without storage forgets the choice. */ }
  setLanguage(next)
}

export function firstLanguage(kept: string | null, wanted: readonly string[]): Language {
  const known = [kept, ...wanted].map(tag => languages.find(name => name === tag?.slice(0, 2).toLowerCase()))
  return known.find(name => name !== undefined) ?? 'en'
}

export function startLanguage() {
  let kept: string | null = null
  try { kept = localStorage.getItem(storageKey) } catch { /* As above. */ }
  setLanguage(firstLanguage(kept, navigator.languages.slice(0, 1)))
}

export function format(value: number, options: Intl.NumberFormatOptions = {}) {
  const key = language + JSON.stringify(options)
  let found = numbers.get(key)
  if (!found) numbers.set(key, found = new Intl.NumberFormat(locale(), options))
  // A comma between thousands would read as a decimal comma once typed again.
  return language === 'en' ? found.format(value).replaceAll(',', '\u202f') : found.format(value)
}

/** Every digit of a number, with the decimal mark of the language. */
export function exact(value: number | string) {
  return language === 'fr' ? String(value).replace('.', ',') : String(value)
}

/** What a person types for a number, kept with a decimal point. Only here does the language decide how a text reads,
 * so a later change of language never reads it again. A comma that could mean two values stays, and no number has one. */
export const typedNumber = (text: string) => language === 'fr' && /^[^.,]*,[^.,]*$/u.test(text) ? text.replace(',', '.') : text

/** The same text for its box. */
export const shownNumber = (text: string) => text.includes(',') ? text : exact(text)

/** A measure of a sentence of the server, with all its digits. */
export const figure = (value = '') => exact(Number(value))

/** A length of time, never longer than it was. */
export function duration(seconds: number) {
  if (seconds < 120) return `${Math.floor(seconds)} s`
  const [minutes, rest] = [Math.floor(seconds / 60), Math.floor(seconds % 60)]
  if (minutes < 120) return `${minutes} min${rest ? ` ${rest} s` : ''}`
  return `${Math.floor(minutes / 60)} h${minutes % 60 ? ` ${minutes % 60} min` : ''}`
}
/** The same with every second and fraction, for two times to compare. */
export function wholeDuration(seconds: number) {
  const [whole, part] = String(seconds).split('.')
  const at = Number(whole)
  const parts = [[Math.floor(at / 3600), 'h'], [Math.floor(at % 3600 / 60), 'min'], [exact(`${at % 60}${part ? `.${part}` : ''}`), 's']]
  return parts.filter(([many]) => Number(many) !== 0).map(words => words.join(' ')).join(' ') || '0 s'
}
/** A moment in UTC. */
export function moment(iso: string) {
  return new Intl.DateTimeFormat(locale(), { dateStyle: 'medium', timeStyle: 'medium', timeZone: 'UTC' }).format(new Date(iso))
}

/** An English message to keep in a state or an error. `say` gives it in the language of the moment. */
export function message(pick: (texts: Texts) => string) {
  const text = pick(en)
  ownMessages.set(text, pick)
  return text
}

/** Keeps the codes that the server sends beside its sentences. */
export function learn(response: unknown) {
  if (!response || typeof response !== 'object' || !('codes' in response)) return
  for (const [sentence, phrase] of Object.entries(response.codes as Record<string, Phrase>)) phrases.set(sentence, phrase)
}

function phraseText({ code, values }: Phrase): string | undefined {
  const write = (t().server as Record<string, Say | null | undefined>)[code]
  return write?.(...values.map(value => typeof value === 'string' ? value : phraseText(value) ?? ''))
}

/** Splits a message from the status that the transport adds to it. */
const split = (text: string) => /^(.*?)( \(HTTP \d+\))?$/su.exec(text)!.slice(1) as [string, string | undefined]

/** A message in the current language, or the English sentence when nothing translates it. */
export function say(text: string) {
  if (language === 'en') return text
  const [sentence, status = ''] = split(text)
  const phrase = phrases.get(sentence)
  const said = ownMessages.get(sentence)?.(t()) ?? (phrase && phraseText(phrase))
  return said === undefined ? text : said + status
}

/** The same without keys, codes and status, for a person who prepares a first study. */
export function plain(text: string) {
  const [sentence] = split(text)
  const phrase = phrases.get(sentence)
  const why = phrase?.code === 'refused' ? phrase.values[1]! : phrase
  const own = ownMessages.get(sentence)?.(t()) ?? (typeof why === 'object' ? phraseText(why) : undefined)
    ?? sentence.replace(/^Correct \w+: /u, '').replace(/\.? Nothing was saved\.$/u, '.')
  return own.charAt(0).toUpperCase() + own.slice(1)
}

/** True when the server gave this code to the message. */
export const isCode = (text: string, code: keyof Texts['server']) => phrases.get(split(text)[0])?.code === code
