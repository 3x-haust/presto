export type Platform = 'ios' | 'android' | 'mac' | 'other';

function detect(): Platform {
  if (typeof navigator === 'undefined') return 'other';
  const forced = new URLSearchParams(location.search).get('platform');
  if (forced === 'ios' || forced === 'android' || forced === 'mac') return forced;
  const ua = navigator.userAgent;
  if (/Android/.test(ua)) return 'android';
  if (/iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1)) return 'ios';
  if (/Mac/.test(navigator.platform || ua)) return 'mac';
  return 'other';
}

export const platform = detect();
export const phone = platform === 'ios' || platform === 'android';

export function biometricWords(s: string, ko: boolean): string {
  if (!s.includes('Touch ID')) return s;
  if (platform === 'ios') return s.split('Touch ID').join('Face ID');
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
