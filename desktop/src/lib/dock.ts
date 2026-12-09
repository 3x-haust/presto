import { inTauri } from './api';

type Saved = { x: number; y: number; w: number; h: number };
let saved: Saved | null = null;

export const PANEL = { w: 380, h: 520 };

export async function dock(): Promise<void> {
  if (!inTauri || saved) return;
  const { getCurrentWindow, currentMonitor, LogicalSize, LogicalPosition } = await import('@tauri-apps/api/window');
  const win = getCurrentWindow();
  const scale = await win.scaleFactor();
  const pos = (await win.outerPosition()).toLogical(scale);
  const size = (await win.outerSize()).toLogical(scale);
  saved = { x: pos.x, y: pos.y, w: size.width, h: size.height };
  const mon = await currentMonitor();
  const area = mon ? { x: mon.workArea.position.x / mon.scaleFactor, y: mon.workArea.position.y / mon.scaleFactor, h: mon.workArea.size.height / mon.scaleFactor } : { x: 0, y: 0, h: 900 };
  await win.setAlwaysOnTop(true);
  await win.setSize(new LogicalSize(PANEL.w, PANEL.h));
  await win.setPosition(new LogicalPosition(area.x + 20, area.y + Math.max(20, (area.h - PANEL.h) / 2)));
}

export async function undock(): Promise<void> {
  if (!inTauri || !saved) return;
  const { getCurrentWindow, LogicalSize, LogicalPosition } = await import('@tauri-apps/api/window');
  const win = getCurrentWindow();
  const s = saved;
  saved = null;
  await win.setAlwaysOnTop(false);
  await win.setSize(new LogicalSize(s.w, s.h));
  await win.setPosition(new LogicalPosition(s.x, s.y));
  await win.setFocus();
}
