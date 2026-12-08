<script lang="ts">
  import { untrack } from 'svelte';
  import Icon from '../components/Icon.svelte';
  import ItemIcon from '../components/ItemIcon.svelte';
  import Empty from '../components/Empty.svelte';
  import Modal from '../components/Modal.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Strength from '../components/Strength.svelte';
  import TotpRing from '../components/TotpRing.svelte';
  import { api, openSite } from '../lib/api';
  import { fieldLabel, t, typeName, type Key } from '../lib/i18n';
  import { SENSITIVE, siteHost } from '../lib/kinds';
  import { app, copyField, refreshItems, toastError } from '../lib/state.svelte';
  import { ago, date, mod } from '../lib/util';
  import type { ActivityEntry, Detail } from '../lib/types';

  let { mode }: { mode: 'wide' | 'medium' | 'compact' } = $props();

  let item = $state<Detail | null>(null);
  let shown = $state<Record<string, string>>({});
  let totp = $state<{ code: string; left: number; period: number } | null>(null);
  let acts = $state<ActivityEntry[]>([]);
  let showHistory = $state(false);
  let confirmDelete = $state(false);
  let passkeyToDelete = $state<{ credentialId: string; rpId: string } | null>(null);
  let flash = $state<string | null>(null);

  async function load(id: string) {
    try {
      const d = await api.itemOpen(id);
      if (app.selected !== id) return;
      item = d;
      acts = (await api.activity(id)).slice(0, 6);
    } catch (e) {
      toastError(e);
    }
  }

  $effect(() => {
    const id = app.selected;
    void app.revision;
    if (!id) {
      item = null;
      return;
    }
    untrack(() => {
      if (item?.id !== id) {
        shown = {};
        totp = null;
        showHistory = false;
      }
      load(id);
    });
  });

  $effect(() => {
    if (!item?.totp) return;
    const id = item.id;
    let stop = false;
    let timer: ReturnType<typeof setTimeout>;
    const tick = async () => {
      if (stop) return;
      try {
        if (!totp || totp.left <= 1) totp = await api.itemTotp(id);
        else totp = { ...totp, left: totp.left - 1 };
      } catch {}
      timer = setTimeout(tick, 1000);
    };
    untrack(tick);
    return () => {
      stop = true;
      clearTimeout(timer);
    };
  });

  async function reveal(field: string) {
    if (!item) return;
    if (shown[field] !== undefined) {
      const { [field]: _, ...rest } = shown;
      shown = rest;
      return;
    }
    try {
      const r = await api.itemReveal(item.id, field);
      shown = { ...shown, [field]: r.value };
    } catch (e) {
      toastError(e);
    }
  }

  async function copy(field: string, key = field) {
    if (!item) return;
    if (await copyField(item.id, field)) {
      flash = key;
      setTimeout(() => flash === key && (flash = null), 1200);
    }
  }

  async function favorite() {
    if (!item) return;
    try {
      await api.itemFavorite(item.id, !item.favorite);
      item.favorite = !item.favorite;
      await refreshItems();
    } catch (e) {
      toastError(e);
    }
  }

  async function setAccess(v: string) {
    if (!item) return;
    try {
      await api.itemSetAccess(item.id, v === 'default' ? null : v);
      await refreshItems();
    } catch (e) {
      toastError(e);
    }
  }

  async function remove() {
    if (!item) return;
    try {
      await api.itemDelete(item.id);
      confirmDelete = false;
      app.selected = null;
      if (mode === 'compact') app.compactPane = 'list';
      await refreshItems();
    } catch (e) {
      toastError(e);
    }
  }

  async function removePasskey() {
    if (!item || !passkeyToDelete) return;
    try {
      await api.itemPasskeyDelete(item.id, passkeyToDelete.credentialId);
      passkeyToDelete = null;
      await load(item.id);
      await refreshItems();
    } catch (e) {
      toastError(e);
    }
  }

  function edit() {
    if (!item) return;
    app.editing = { id: item.id, type: item.type };
  }

  function keys(e: KeyboardEvent) {
    if (!item || app.sheet || app.editing || app.prompts.length) return;
    const el = e.target as HTMLElement;
    if (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA') return;
    const cmd = e.metaKey || e.ctrlKey;
    if (cmd && e.key.toLowerCase() === 'e') {
      e.preventDefault();
      edit();
    } else if (cmd && e.shiftKey && e.key.toLowerCase() === 'c' && item.passwordLabel) {
      e.preventDefault();
      copy('password', item.passwordLabel);
    } else if (cmd && e.altKey && e.key.toLowerCase() === 'c' && item.usernameLabel) {
      e.preventDefault();
      copy('username', item.usernameLabel);
    } else if (cmd && e.key === 'Backspace') {
      e.preventDefault();
      confirmDelete = true;
    }
  }

  const accessValue = $derived(item ? (item.accessSet ? item.access : 'default') : 'default');
  const defaultAccess = $derived(item && SENSITIVE.includes(item.type) ? 'never' : (app.status?.agentDefault ?? 'unlocked'));
  const accessOptions = $derived([
    { value: 'default', label: t('access.default', { v: t(`access.${defaultAccess}` as Key) }) },
    { value: 'always', label: t('access.always') },
    { value: 'unlocked', label: t('access.unlocked') },
    { value: 'never', label: t('access.never') },
  ]);

  function actionText(a: string) {
    const k = `act.${a}`;
    return t(k as Key) === k ? a : t(k as Key);
  }

  function spaced(code: string) {
    return code.length === 6 ? `${code.slice(0, 3)} ${code.slice(3)}` : code;
  }
</script>

<svelte:window onkeydown={keys} />

<div class="bar drag">
  {#if mode === 'compact'}
    <button class="btn quiet" onclick={() => (app.compactPane = 'list')}><Icon name="chevronLeft" />{t('common.back')}</button>
  {/if}
  <span class="spacer"></span>
  {#if item}
    <button class="btn quiet icon" class:fav={item.favorite} onclick={favorite} title={item.favorite ? t('detail.unfavorite') : t('detail.favorite')} aria-label={t('detail.favorite')}>
      <Icon name={item.favorite ? 'starFill' : 'star'} />
    </button>
    <button class="btn quiet icon" onclick={() => (app.sheet = { name: 'share', id: item!.id, title: item!.title })} title={t('detail.share')} aria-label={t('detail.share')}><Icon name="share" /></button>
    <button class="btn quiet icon" onclick={() => (confirmDelete = true)} title={t('common.delete')} aria-label={t('common.delete')}><Icon name="trash" /></button>
    <button class="btn" onclick={edit} title={`${t('common.edit')} (${mod}E)`}>{t('common.edit')}</button>
  {/if}
</div>

<div class="scroll">
  {#if !item}
    {#if app.items.length}
      <Empty icon="key" tone="muted" title={t('detail.pick')} body={t('detail.pickBody', { key: `${mod}N` })} />
    {:else}
      <Empty icon="shieldCheck" tone="muted" title={t('detail.emptyVaultTitle')} body={t('detail.emptyVaultBody')} />
    {/if}
  {:else}
    {#key item.id}
      <article>
        <div class="hero">
          <ItemIcon type={item.type} title={item.title} size={48} />
          <div>
            <h1 class="selectable">{item.title}</h1>
            <p class="faint">{typeName(item.type)}{item.folder ? ` · ${item.folder}` : ''}</p>
          </div>
        </div>

        {#if item.fields.length || item.totp || item.passkeys.length || item.sites.length || item.notes}
          <div class="group">
            {#each item.fields as f (f.label)}
              {@const isShown = shown[f.label] !== undefined}
              <div class="field" class:flash={flash === f.label}>
                <button class="main" onclick={() => !f.empty && copy(f.label)} disabled={f.empty} title={t('common.copy')}>
                  <span class="label">{fieldLabel(f.label)}</span>
                  {#if f.secret}
                    {#if isShown}
                      <span class="value mono selectable">{shown[f.label]}</span>
                    {:else}
                      <span class="value dots">{f.empty ? '—' : '••••••••••••'}</span>
                    {/if}
                  {:else}
                    <span class="value selectable" class:empty={f.empty}>{f.value || '—'}</span>
                  {/if}
                </button>
                <span class="tools">
                  {#if f.secret && f.strength != null && !f.empty}<Strength score={f.strength} />{/if}
                  {#if f.secret && !f.empty}
                    <button class="btn quiet sm hover" onclick={() => reveal(f.label)}>{isShown ? t('common.hide') : t('common.show')}</button>
                  {/if}
                  {#if !f.empty}
                    <button class="btn quiet icon hover" onclick={() => copy(f.label)} aria-label={t('common.copy')}><Icon name={flash === f.label ? 'check' : 'copy'} size={15} /></button>
                  {/if}
                </span>
              </div>
            {/each}
            {#if item.totp}
              <div class="field" class:flash={flash === 'totp'}>
                <button class="main" onclick={() => copy('totp')}>
                  <span class="label">{t('detail.oneTime')}</span>
                  <span class="value code mono">{totp ? spaced(totp.code) : '••• •••'}</span>
                </button>
                <span class="tools">
                  {#if totp}<span class="left"><TotpRing left={totp.left} period={totp.period} size={16} />{totp.left}s</span>{/if}
                  <button class="btn quiet icon hover" onclick={() => copy('totp')} aria-label={t('common.copy')}><Icon name={flash === 'totp' ? 'check' : 'copy'} size={15} /></button>
                </span>
              </div>
            {/if}
            {#each item.passkeys as pk (pk.credentialId)}
              <div class="field">
                <div class="main static">
                  <span class="label">{t('detail.passkey')}</span>
                  <span class="value pk">{t('detail.passkeyFor', { user: pk.userName || pk.displayName, site: pk.rpId })}</span>
                  <span class="faint small">{t('detail.created', { date: date(pk.createdAt) })}</span>
                </div>
                <span class="tools">
                  <button class="btn quiet icon hover" onclick={() => (passkeyToDelete = pk)} aria-label={t('common.delete')}><Icon name="trash" size={15} /></button>
                </span>
              </div>
            {/each}
            {#each item.sites as s, i}
              <div class="field">
                <button class="main" onclick={() => openSite(s)}>
                  <span class="label">{i === 0 ? t('detail.websites') : ''}</span>
                  <span class="value link">{siteHost(s)}</span>
                </button>
                <span class="tools">
                  <button class="btn quiet icon hover" onclick={() => openSite(s)} title={t('detail.openSite')} aria-label={t('detail.openSite')}><Icon name="external" size={15} /></button>
                </span>
              </div>
            {/each}
            {#if item.notes}
              <div class="field">
                <div class="main static">
                  <span class="label">{t('detail.notes')}</span>
                  <p class="value note selectable">{item.notes}</p>
                </div>
              </div>
            {/if}
          </div>
        {/if}

        {#if item.tags.length}
          <div class="tags">
            {#each item.tags as tg}
              <button class="chip" onclick={() => ((app.filter = { kind: 'tag', name: tg }), (app.compactPane = 'list'))}>{tg}</button>
            {/each}
          </div>
        {/if}

        <section class="block">
          <h3>{t('detail.agent')}</h3>
          <Segmented options={accessOptions} value={accessValue} onchange={setAccess} size="sm" />
          <p class="hint">{t('detail.agentHint')}{SENSITIVE.includes(item.type) ? ` ${t('detail.agentSensitive')}` : ''}</p>
        </section>

        {#if item.passwordLabel}
          <section class="block">
            <button class="disclose" onclick={() => (showHistory = !showHistory)}>
              <span>{t('detail.history')}</span><em>{item.history.length}</em>
              <span class="chev" class:open={showHistory}><Icon name="chevronRight" size={14} /></span>
            </button>
            {#if showHistory}
              <div class="history">
                {#if item.history.length === 0}
                  <p class="faint">{t('detail.historyEmpty')}</p>
                {/if}
                {#each item.history as h, i}
                  {@const key = `history:${i}`}
                  <div class="hrow">
                    <span class="mono value">{shown[key] ?? '••••••••••'}</span>
                    <span class="faint small">{t('detail.until', { date: date(h.until) })}</span>
                    <button class="btn quiet sm" onclick={() => reveal(key)}>{shown[key] ? t('common.hide') : t('common.show')}</button>
                    <button class="btn quiet icon" onclick={() => copy(key)} aria-label={t('common.copy')}><Icon name="copy" /></button>
                  </div>
                {/each}
              </div>
            {/if}
          </section>
        {/if}

        <section class="block">
          <h3>{t('detail.activity')}</h3>
          {#if acts.length === 0}
            <p class="faint">{t('detail.activityEmpty')}</p>
          {:else}
            <ul class="acts">
              {#each acts as a}
                <li>
                  <span class="dot" class:agent={a.by !== 'you'}></span>
                  <span class="what">{actionText(a.action)}{a.by !== 'you' ? ` · ${a.by}` : ''}{a.why ? ` · ${a.why}` : ''}</span>
                  <span class="faint">{ago(a.at)}</span>
                </li>
              {/each}
            </ul>
          {/if}
        </section>

        <p class="meta faint">{t('detail.updated', { date: date(item.updatedAt) })} · {t('detail.created', { date: date(item.createdAt) })}</p>
      </article>
    {/key}
  {/if}
</div>

{#if confirmDelete && item}
  <Modal title={t('detail.deleteTitle', { title: item.title })} icon="trash" tone="danger" onclose={() => (confirmDelete = false)} width={380}>
    <p>{t('detail.deleteBody')}</p>
    {#snippet footer()}
      <button class="btn" onclick={() => (confirmDelete = false)}>{t('common.cancel')}</button>
      <button class="btn danger" onclick={remove}>{t('common.delete')}</button>
    {/snippet}
  </Modal>
{/if}

{#if passkeyToDelete}
  <Modal title={t('detail.passkeyDeleteTitle')} icon="passkey" tone="danger" onclose={() => (passkeyToDelete = null)} width={380}>
    <p>{t('detail.passkeyDeleteBody', { site: passkeyToDelete.rpId })}</p>
    {#snippet footer()}
      <button class="btn" onclick={() => (passkeyToDelete = null)}>{t('common.cancel')}</button>
      <button class="btn danger" onclick={removePasskey}>{t('common.delete')}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .bar {
    flex: none;
    height: var(--h-titlebar);
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 0 var(--sp-3);
  }
  :global(.inset.compact) .bar {
    padding-left: 84px;
  }
  .bar :global(.btn) {
    -webkit-app-region: no-drag;
  }
  .bar > :global(.btn:last-child) {
    margin-left: var(--sp-2);
  }
  .spacer {
    flex: 1;
  }
  .fav {
    color: var(--fg);
  }
  .scroll {
    flex: 1;
    overflow: auto;
    padding: 0 var(--sp-6) var(--sp-10);
  }
  .scroll > :global(.empty) {
    height: 80%;
  }
  article {
    max-width: 600px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: var(--sp-4);
    animation: fade-in var(--dur) var(--ease-out);
  }
  .hero {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: var(--sp-1) 0 var(--sp-1);
  }
  h1 {
    font-size: var(--text-2xl);
    font-weight: var(--w-semibold);
    letter-spacing: var(--tracking-tight);
    line-height: var(--lh-tight);
    word-break: break-word;
  }
  .hero p {
    margin-top: 2px;
    font-size: var(--text-sm);
  }
  .group {
    overflow: hidden;
    border-radius: var(--r-xl);
    background: var(--bg-group);
  }
  .field {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    min-height: 38px;
    padding-right: var(--sp-2);
    transition: background var(--dur) var(--ease);
  }
  .field + .field::before {
    content: '';
    position: absolute;
    top: 0;
    left: var(--sp-3);
    right: 0;
    border-top: 1px solid var(--border);
  }
  .field.flash {
    background: var(--accent-soft);
  }
  .main {
    flex: 1;
    min-width: 0;
    align-self: stretch;
    display: grid;
    grid-template-columns: 112px minmax(0, 1fr);
    align-items: baseline;
    align-content: center;
    column-gap: var(--sp-3);
    row-gap: 2px;
    padding: 9px var(--sp-3);
    border: 0;
    background: transparent;
    text-align: left;
    color: var(--fg);
  }
  .main.static {
    cursor: default;
  }
  .main .label {
    margin: 0;
    font-size: var(--text-md);
    color: var(--fg-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .main > :not(.label) {
    grid-column: 2;
  }
  .value {
    max-width: 100%;
    font-size: var(--text-md);
    white-space: pre-wrap;
    word-break: break-all;
  }
  .value.empty {
    color: var(--fg-3);
  }
  .note {
    word-break: break-word;
    line-height: var(--lh);
  }
  .dots {
    letter-spacing: 0.08em;
    color: var(--fg-2);
  }
  .code {
    font-size: var(--text-lg);
    font-weight: var(--w-semibold);
    letter-spacing: 0.06em;
    color: var(--fg);
  }
  .link {
    color: var(--accent-text);
  }
  .small {
    font-size: var(--text-xs);
  }
  .tools {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .tools :global(.hover) {
    opacity: 0;
    transition: opacity var(--dur-fast) var(--ease);
  }
  .field:hover .tools :global(.hover),
  .tools :global(.hover:focus-visible) {
    opacity: 1;
  }
  .btn.sm {
    height: 22px;
    padding: 0 6px;
    font-size: var(--text-xs);
  }
  .left {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    margin-right: var(--sp-1);
    font-size: var(--text-xs);
    color: var(--fg-2);
    font-variant-numeric: tabular-nums;
  }
  .tools :global(.strength) {
    margin-right: var(--sp-1);
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sp-1);
    margin-top: calc(-1 * var(--sp-1));
  }
  .chip {
    display: inline-flex;
    align-items: center;
    height: 20px;
    padding: 0 var(--sp-2);
    border: 1px solid var(--border-strong);
    border-radius: var(--r-full);
    background: transparent;
    color: var(--fg-2);
    font-size: var(--text-xs);
  }
  .chip:hover {
    color: var(--fg);
    background: var(--bg-hover);
  }
  .block {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--sp-2);
    padding-top: var(--sp-2);
  }
  h3,
  .disclose {
    display: flex;
    align-items: center;
    gap: var(--sp-1);
    font-size: var(--text-md);
    font-weight: var(--w-semibold);
    color: var(--fg);
  }
  .disclose :global(svg) {
    color: var(--fg-3);
  }
  .disclose {
    padding: 0;
    border: 0;
    background: transparent;
  }
  .disclose em {
    font-style: normal;
    font-weight: var(--w-regular);
    color: var(--fg-3);
    font-size: var(--text-sm);
  }
  .chev {
    display: flex;
    transition: transform var(--dur) var(--ease);
  }
  .chev.open {
    transform: rotate(90deg);
  }
  .hint {
    margin: 0;
    font-size: var(--text-xs);
    color: var(--fg-2);
  }
  .history {
    width: 100%;
    animation: fade-in var(--dur) var(--ease-out);
  }
  .hrow {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: var(--sp-1) 0;
  }
  .hrow .value {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .acts {
    width: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .acts li {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: 2px 0;
    font-size: var(--text-sm);
  }
  .acts .dot {
    width: 5px;
    height: 5px;
    color: var(--border-strong);
  }
  .acts .dot.agent {
    color: var(--accent-press);
  }
  .acts .what {
    flex: 1;
    min-width: 0;
    color: var(--fg-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .acts li > .faint {
    font-size: var(--text-xs);
  }
  .meta {
    font-size: var(--text-xs);
    padding-top: var(--sp-1);
  }
  @media (max-width: 640px) {
    .scroll {
      padding: 0 var(--sp-4) var(--sp-8);
    }
    .main {
      grid-template-columns: 88px minmax(0, 1fr);
    }
  }
</style>
