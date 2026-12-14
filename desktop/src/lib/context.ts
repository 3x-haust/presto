import type { MenuEntry } from '../components/Menu.svelte';
import { inTauri } from './api';

export async function popup(entries: MenuEntry[]) {
  if (!inTauri) return;
  const { Menu } = await import('@tauri-apps/api/menu');
  const menu = await Menu.new({
    items: entries.map((x) =>
      x === 'sep'
        ? { item: 'Separator' as const }
        : { text: x.label, enabled: !x.disabled, accelerator: undefined, action: () => x.onselect() },
    ),
  });
  await menu.popup();
}

export function allowNativeMenu(target: EventTarget | null) {
  const el = target as HTMLElement | null;
  if (!el?.closest) return false;
  if (el.closest('input, textarea, [contenteditable="true"]')) return true;
  const sel = window.getSelection();
  return !!sel && !sel.isCollapsed;
}
