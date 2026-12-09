export type Platform = 'ios' | 'android' | 'mac' | 'windows' | 'linux' | 'other';

function detect(): Platform {
  if (typeof navigator === 'undefined') return 'other';
  const forced = new URLSearchParams(location.search).get('platform');
  if (forced === 'ios' || forced === 'android' || forced === 'mac' || forced === 'windows' || forced === 'linux') return forced;
  const ua = navigator.userAgent;
  if (/Android/.test(ua)) return 'android';
  if (/iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1)) return 'ios';
  if (/Mac/.test(navigator.platform || ua)) return 'mac';
  if (/Win/.test(navigator.platform || ua)) return 'windows';
  if (/Linux|X11/.test(navigator.platform || ua)) return 'linux';
  return 'other';
}

export const platform = detect();
export const phone = platform === 'ios' || platform === 'android';
export const ownFrame = platform === 'windows' || platform === 'linux';

export function biometricWords(s: string, ko: boolean): string {
  if (!s.includes('Touch ID')) return s;
  if (platform === 'ios') return s.split('Touch ID').join('Face ID');
  if (platform === 'windows') return s.split('Touch ID').join('Windows Hello');
  if (platform !== 'android') return s;
  if (ko) {
    return s
      .split('Touch ID로').join('지문으로')
      .split('Touch ID를').join('지문을')
      .split('Touch ID가').join('지문이')
      .split('Touch ID는').join('지문은')
      .split('Touch ID').join('지문');
  }
  const out = s.split('Touch ID').join('fingerprint');
  return out.replace(/(^|[.!?]\s+)fingerprint/g, (_, p) => `${p}Fingerprint`);
}
