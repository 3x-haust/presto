import { app, refreshItems, remember } from './state.svelte';
import { api } from './api';
import { mockEmit } from './mock';
import { lang, t } from './i18n';

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

async function click(selector: string, text?: string) {
  for (let i = 0; i < 40; i++) {
    const els = [...document.querySelectorAll<HTMLElement>(selector)];
    const el = text ? els.find((e) => e.textContent?.includes(text)) : els[0];
    if (el) {
      el.click();
      return;
    }
    await wait(50);
  }
}

function select(title: string) {
  const item = app.items.find((i) => i.title === title || i.title.startsWith(title));
  if (item) app.selected = item.id;
}

export async function play(scene: string) {
  const first = app.items.find((i) => i.title === 'GitHub')?.id ?? null;
  switch (scene) {
    case 'detail':
      app.selected = first;
      break;
    case 'picked':
      app.selected = first;
      app.picked = app.items.slice(0, 4).map((i) => i.id);
      break;
    case 'trash': {
      const ids = app.items.slice(0, 3).map((i) => i.id);
      await api.itemsDelete(ids);
      await refreshItems();
      app.filter = { kind: 'deleted' };
      app.selected = ids[0];
      break;
    }
    case 'reveal':
      app.selected = first;
      await wait(150);
      await click('.field .eye');
      await click('.disclose');
      break;
    case 'card':
      select(app.items.find((i) => i.type === 'card')?.title ?? '');
      break;
    case 'edit':
      app.selected = first;
      app.editing = { id: first, type: 'login' };
      break;
    case 'edit-gen':
      app.selected = first;
      app.editing = { id: first, type: 'login' };
      await wait(250);
      await click(`.ftools button[title="${t('edit.generate')}"]`);
      break;
    case 'new-item':
      app.sheet = { name: 'new-item' };
      break;
    case 'search-empty':
      app.query = 'zzzz';
      break;
    case 'favorites':
      app.filter = { kind: 'favorites' };
      app.selected = first;
      break;
    case 'watchtower':
      app.page = { kind: 'watchtower' };
      break;
    case 'watchtower-leaks':
      app.page = { kind: 'watchtower' };
      await wait(150);
      await click('.leak .btn');
      break;
    case 'generator':
      app.page = { kind: 'generator' };
      break;
    case 'activity':
      app.page = { kind: 'activity' };
      break;
    case 'settings':
      app.page = { kind: 'settings' };
      break;
    case 'settings-sharing':
      app.page = { kind: 'settings', section: 'sharing' };
      break;
    case 'import':
      app.sheet = { name: 'import' };
      await wait(100);
      await click('.panel .drop');
      break;
    case 'export':
      app.sheet = { name: 'export' };
      break;
    case 'change-password':
      app.sheet = { name: 'change-password' };
      break;
    case 'new-recovery':
      app.sheet = { name: 'new-recovery' };
      break;
    case 'secret-key':
      app.sheet = { name: 'secret-key' };
      break;
    case 'emergency':
      app.sheet = { name: 'emergency' };
      break;
    case 'reset':
      app.sheet = { name: 'reset' };
      break;
    case 'share':
      app.selected = first;
      app.sheet = { name: 'share', id: first!, title: 'GitHub' };
      break;
    case 'receive':
      app.sheet = { name: 'receive', path: '/Users/mina/Downloads/Office Wi-Fi.prestoshare' };
      break;
    case 'biometric-offer':
      app.sheet = { name: 'biometric-offer' };
      break;
    case 'agent-ask':
      app.selected = first;
      mockEmit('agent-ask', { prompt: 1, timeout: 60, agent: 'Claude Code', title: 'GitHub', item: first, why: lang === 'ko' ? '배포 상태 확인' : 'check the deploy status' });
      break;
    case 'save-ask':
      mockEmit('save-ask', { prompt: 2, timeout: 120, url: 'https://linear.app/login', title: 'Linear', username: 'mina@studio.kr', update: false });
      break;
    case 'passkey-ask':
      mockEmit('passkey-ask', { prompt: 3, timeout: 60, create: false, rpId: 'github.com', userName: 'mina.park', title: 'GitHub' });
      break;
    case 'drop':
      app.selected = first;
      await wait(50);
      window.dispatchEvent(new CustomEvent('presto-mock-drop'));
      break;
    case 'copied':
      app.selected = first;
      await wait(200);
      document.querySelectorAll<HTMLElement>('.field .main')[1]?.click();
      break;
    case 'agent-menu':
      app.selected = first;
      await wait(200);
      await click('.field.pick');
      break;
    case 'more-menu':
      app.selected = first;
      await wait(200);
      await click('.bar .btn[aria-haspopup="menu"]');
      break;
    case 'plus-menu':
      app.selected = first;
      await wait(100);
      await click('.toolbar .new');
      break;
    case 'issue':
      select('Google');
      break;
    case 'large-type':
      app.selected = first;
      await wait(200);
      await click('.bar .btn[aria-haspopup="menu"]');
      await wait(100);
      await click('.menu .item', t('detail.largeType'));
      break;
    case 'records':
      app.selected = first;
      await wait(200);
      await click('.disclose');
      break;
    case 'revealed-pw':
      app.selected = first;
      await wait(200);
      await click('.field .eye');
      break;
    case 'folded':
      remember('folded', ['tags']);
      app.selected = first;
      break;
    case 'side-hidden':
      remember('sidebarHidden', true);
      app.selected = first;
      break;
    case 'category-menu':
      app.selected = first;
      await wait(150);
      await click('.list .cat');
      break;
    case 'category':
      app.category = 'login';
      app.selected = first;
      break;
    case 'recent':
      app.sort = 'recent';
      app.selected = first;
      break;
    case 'settings-security':
      app.page = { kind: 'settings', section: 'security' };
      break;
    case 'settings-agents':
      app.page = { kind: 'settings', section: 'agents' };
      break;
    case 'settings-data':
      app.page = { kind: 'settings', section: 'data' };
      break;
    case 'settings-sync':
      app.page = { kind: 'settings', section: 'sync' };
      break;
    case 'add-device':
      app.page = { kind: 'settings', section: 'sync' };
      app.sheet = { name: 'add-device' };
      break;
    case 'pick':
      remember('startHidden', true);
      break;
    case 'forgot':
      await click('button', t('unlock.forgot'));
      break;
  }
}
