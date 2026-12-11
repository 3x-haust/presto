import { api, inTauri, type Browser } from './api';
import { phone } from './platform';

export function guideStart(mode: 'ext' | 'export', b: Browser) {
  if (!inTauri || phone) return;
  api.buddyShow({ mode, id: b.id, kind: b.kind, name: b.name, icon: b.icon }).catch(() => {});
}

export function guideFound(mode: 'ext' | 'export', text: string) {
  if (!inTauri || phone) return;
  api.buddyDone(mode, text).catch(() => {});
}
