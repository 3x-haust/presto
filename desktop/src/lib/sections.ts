import { phone } from './platform';

const ALL = [
  ['general', 'sliders'],
  ['security', 'shield'],
  ['agents', 'bot'],
  ['sync', 'sync'],
  ['sharing', 'share'],
  ['data', 'file'],
] as const;

export const SECTIONS = phone ? ALL.filter(([id]) => id !== 'agents') : ALL;
export type Section = (typeof ALL)[number][0];
