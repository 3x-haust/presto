<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import Switch from '../components/Switch.svelte';
  import Modal from '../components/Modal.svelte';
  import PasswordInput from '../components/PasswordInput.svelte';
  import { api, failOf, pickFile, pickFolder } from '../lib/api';
  import { errorText, t, type Key } from '../lib/i18n';
  import { app, copyValue, refreshStatus, toast, toastError } from '../lib/state.svelte';
  import { ago, isMac } from '../lib/util';

  let { section, mode = 'wide' }: { section?: string; mode?: 'wide' | 'medium' | 'compact' } = $props();

  const SECTIONS = ['general', 'security', 'agents', 'sync', 'sharing', 'data'] as const;
  const ICONS: Record<string, string> = { general: 'gear', security: 'lock', agents: 'bot', sync: 'cloud', sharing: 'share', data: 'download' };
  const LOCKS: [number, Key][] = [
    [15, 'set.lock15m'],
    [60, 'set.lock1h'],
    [240, 'set.lock4h'],
    [480, 'set.lock8h'],
    [1440, 'set.lock1d'],
    [10080, 'set.lock1w'],
    [0, 'set.lockNever'],
  ];

  let current = $state<string>('general');
  let shareKey = $state<{ key: string; check: string } | null>(null);
  let syncBusy = $state(false);
  let alwaysAsk = $state(false);
  let alwaysPw = $state('');
  let alwaysError = $state('');

  async function always(on: boolean) {
    if (on) {
      alwaysPw = '';
      alwaysError = '';
      alwaysAsk = true;
      return;
    }
    await run(() => api.setAlwaysWhileLocked(false, null));
  }

  async function alwaysConfirm() {
    try {
      app.status = await api.setAlwaysWhileLocked(true, alwaysPw);
      alwaysPw = '';
      alwaysAsk = false;
    } catch (e) {
      alwaysError = errorText(failOf(e));
    }
  }

  const s = $derived(app.status);

  $effect(() => {
    if (section && (SECTIONS as readonly string[]).includes(section)) current = section;
  });

  $effect(() => {
    if (app.status && !app.status.locked && !shareKey) api.shareKey().then((r) => (shareKey = r)).catch(() => {});
  });

  async function run<T>(fn: () => Promise<T>) {
    try {
      const r = await fn();
      if (r && typeof r === 'object' && 'exists' in r) app.status = r as never;
      else await refreshStatus();
      return r;
    } catch (e) {
      toastError(e);
      await refreshStatus();
    }
  }

  async function touchId(on: boolean) {
    if (on) await run(() => api.enableBiometric(t('bio.enableReason')));
    else await run(() => api.disableBiometric());
  }

  async function chooseSync() {
    const f = await pickFolder();
    if (!f) return;
    syncBusy = true;
    const r = await run(() => api.syncSet(f));
    if (r) toast(t('common.done'));
    syncBusy = false;
  }

  async function syncNow() {
    syncBusy = true;
    await run(() => api.syncNow());
    syncBusy = false;
  }

  async function openShare() {
    const p = await pickFile([{ name: 'Presto share', extensions: ['prestoshare'] }]);
    if (p) app.sheet = { name: 'receive', path: p };
  }

  const shortcut = isMac ? '⌘ ⇧ Space' : 'Ctrl Shift Space';
</script>

{#snippet updown()}
  <svg class="ud" width="8" height="12" viewBox="0 0 8 12" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m1.2 4.2 2.8-2.8 2.8 2.8M1.2 7.8 4 10.6l2.8-2.8" /></svg>
{/snippet}

<div class="settings" class:compact={mode === 'compact'}>
  <nav class="sections" aria-label={t('set.title')}>
    {#each SECTIONS as id}
      <button class="sec" class:on={current === id} aria-current={current === id ? 'page' : undefined} onclick={() => (current = id)}>
        <Icon name={ICONS[id]} />
        <span>{t(`set.${id}` as Key)}</span>
      </button>
    {/each}
  </nav>

  <div class="wrap">
    {#if s}
      {#key current}
        <div class="content">
          <h1>{t(`set.${current}` as Key)}</h1>

          {#if current === 'general'}
            <div class="group">
              <div class="row">
                <div class="text"><b>{t('set.autoLock')}</b><span>{t('set.lockAlso')}</span></div>
                <label class="pop">
                  <select value={s.autoLockMinutes} onchange={(e) => run(() => api.setAutoLock(Number((e.target as HTMLSelectElement).value)))} aria-label={t('set.autoLock')}>
                    {#each LOCKS as [m, k]}<option value={m}>{t(k)}</option>{/each}
                  </select>
                  {@render updown()}
                </label>
              </div>
              <div class="row">
                <div class="text"><b>{t('set.quick')}</b></div>
                <span class="keys">{shortcut}</span>
              </div>
            </div>
          {:else if current === 'security'}
            <h2>{t('set.groupUnlock')}</h2>
            <div class="group">
              <div class="row">
                <div class="text">
                  <b>{t('set.touchId')}</b>
                  {#if !s.biometric.available}<span>{t('set.touchIdNone')}</span>{/if}
                </div>
                <Switch checked={s.biometric.enabled} disabled={!s.biometric.available} label={t('set.touchId')} onchange={touchId} />
              </div>
              {#if s.biometric.enabled}
                <div class="row">
                  <div class="text"><b>{t('set.verify')}</b></div>
                  <label class="pop">
                    <select value={s.biometric.verifyDays} onchange={(e) => run(() => api.setVerifyDays(Number((e.target as HTMLSelectElement).value)))} aria-label={t('set.verify')}>
                      <option value={0}>{t('set.verifyOff')}</option>
                      {#each [14, 30, 90] as n}<option value={n}>{t('set.verifyDays', { n })}</option>{/each}
                    </select>
                    {@render updown()}
                  </label>
                </div>
              {/if}
              <div class="row">
                <div class="text"><b>{t('set.changePassword')}</b></div>
                <button class="btn" onclick={() => (app.sheet = { name: 'change-password' })}>{t('set.change')}</button>
              </div>
            </div>
            <h2>{t('set.groupRecovery')}</h2>
            <div class="group">
              <div class="row">
                <div class="text"><b>{t('set.recoveryKey')}</b><span>{t('set.recoveryKeyHint')}</span></div>
                <button class="btn" onclick={() => (app.sheet = { name: 'new-recovery' })}>{t('set.newKey')}</button>
              </div>
              <div class="row">
                <div class="text"><b>{t('set.secretKey')}</b><span>{t('set.secretKeyHint')}</span></div>
                <button class="btn" onclick={() => (app.sheet = { name: 'secret-key' })}>{t('set.showSecretKey')}</button>
              </div>
              <div class="row">
                <div class="text"><b>{t('set.emergency')}</b><span>{t('set.emergencyHint')}</span></div>
                <button class="btn" onclick={() => (app.sheet = { name: 'emergency' })}>{t('set.emergencyButton')}</button>
              </div>
            </div>
          {:else if current === 'agents'}
            <div class="group">
              <div class="row">
                <div class="text"><b>{t('set.agentDefault')}</b><span>{t('set.agentSensitive')}</span></div>
                <label class="pop">
                  <select value={s.agentDefault} onchange={(e) => run(() => api.setAgentDefault((e.target as HTMLSelectElement).value))} aria-label={t('set.agentDefault')}>
                    {#each ['always', 'unlocked', 'never'] as v}<option value={v}>{t(`access.${v}` as Key)}</option>{/each}
                  </select>
                  {@render updown()}
                </label>
              </div>
              <div class="row">
                <div class="text"><b>{t('set.alwaysLocked')}</b><span>{t('set.alwaysLockedHint')}</span></div>
                <Switch checked={s.alwaysWhileLocked} label={t('set.alwaysLocked')} onchange={always} />
              </div>
            </div>
            <div class="group">
              <button class="row link" onclick={() => (app.page = { kind: 'activity' })}>
                <div class="text"><b>{t('set.agentActivity')}</b></div>
                <Icon name="chevronRight" size={14} />
              </button>
            </div>
          {:else if current === 'sync'}
            <div class="group">
              <div class="row">
                <div class="text">
                  <b>{t('set.syncTitle')}</b>
                  {#if s.sync}<span class="mono path">{s.sync}</span>{:else}<span>{t('set.syncOff')}</span>{/if}
                </div>
                {#if s.sync}
                  <button class="btn" disabled={syncBusy} onclick={chooseSync}>{t('set.syncChange')}</button>
                {:else}
                  <button class="btn primary" disabled={syncBusy} onclick={chooseSync}>{t('set.syncChoose')}</button>
                {/if}
              </div>
              {#if s.sync}
                <div class="row">
                  <div class="text">
                    <b>{t('set.syncNow')}</b>
                    {#if s.lastSync}
                      {#if s.lastSync.ok}
                        <span>{t('set.syncLast', { when: ago(s.lastSync.at), n: s.lastSync.devices ?? 1 })}</span>
                      {:else}
                        <span class="bad">{t('set.syncFailed', { error: s.lastSync.error ?? '' })}</span>
                      {/if}
                    {/if}
                  </div>
                  <button class="btn" disabled={syncBusy} onclick={syncNow}><Icon name="refresh" size={14} />{t('set.syncNow')}</button>
                </div>
                <div class="row">
                  <div class="text"><b>{t('set.syncStop')}</b></div>
                  <button class="btn" disabled={syncBusy} onclick={() => run(() => api.syncOff())}>{t('set.syncStop')}</button>
                </div>
              {/if}
            </div>
            <p class="foot">{t('set.syncHint')}</p>
          {:else if current === 'sharing'}
            <div class="group">
              <div class="row col">
                <div class="text"><b>{t('set.shareKey')}</b><span>{t('set.shareKeyHint')}</span></div>
                {#if shareKey}
                  <div class="sharekey mono selectable">{shareKey.key}</div>
                  <div class="checkline">
                    <span class="faint">{t('set.shareCheck')}</span><span class="digits mono">{shareKey.check}</span>
                    <span class="grow"></span>
                    <button class="btn" onclick={() => copyValue(shareKey!.key, false)}><Icon name="copy" size={14} />{t('set.shareCopy')}</button>
                  </div>
                {/if}
              </div>
            </div>
            <div class="group">
              <button class="row link" onclick={openShare}>
                <div class="text"><b>{t('set.openShare')}</b></div>
                <Icon name="chevronRight" size={14} />
              </button>
            </div>
          {:else if current === 'data'}
            <h2>{t('set.groupData')}</h2>
            <div class="group">
              <button class="row link" onclick={() => (app.sheet = { name: 'import' })}>
                <div class="text"><b>{t('set.import')}</b><span>{t('set.importHint')}</span></div>
                <Icon name="chevronRight" size={14} />
              </button>
              <button class="row link" onclick={() => (app.sheet = { name: 'export' })}>
                <div class="text"><b>{t('set.export')}</b><span>{t('set.exportHint')}</span></div>
                <Icon name="chevronRight" size={14} />
              </button>
            </div>
            <h2 class="danger-title">{t('set.danger')}</h2>
            <div class="group">
              <div class="row">
                <div class="text"><b>{t('set.reset')}</b><span>{t('set.resetHint')}</span></div>
                <button class="btn danger-outline" onclick={() => (app.sheet = { name: 'reset' })}>{t('set.reset')}…</button>
              </div>
            </div>
            <p class="version faint">{t('set.version', { v: __APP_VERSION__ })}<br /><span class="mono">{s.vaultPath}</span></p>
          {/if}
        </div>
      {/key}
    {/if}
  </div>
</div>

{#if alwaysAsk}
  <Modal title={t('set.alwaysLocked')} icon="lock" onclose={() => ((alwaysAsk = false), (alwaysPw = ''))} width={400}>
    <p>{t('common.enterPassword')}</p>
    <PasswordInput bind:value={alwaysPw} autofocus onenter={alwaysConfirm} invalid={!!alwaysError} />
    {#if alwaysError}<p class="error-text">{alwaysError}</p>{/if}
    {#snippet footer()}
      <button class="btn" onclick={() => ((alwaysAsk = false), (alwaysPw = ''))}>{t('common.cancel')}</button>
      <button class="btn primary" disabled={!alwaysPw} onclick={alwaysConfirm}>{t('common.on')}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .settings {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: var(--w-list) minmax(0, 1fr);
  }
  .settings.compact {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: auto minmax(0, 1fr);
  }
  .sections {
    display: flex;
    flex-direction: column;
    gap: 1px;
    padding: var(--sp-3) var(--sp-2);
    border-right: 1px solid var(--border);
    background: var(--bg-list);
    overflow: auto;
  }
  .compact .sections {
    flex-direction: row;
    padding: var(--sp-2);
    border-right: 0;
    border-bottom: 1px solid var(--border);
    scrollbar-width: none;
  }
  .sec {
    flex: none;
    height: 30px;
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 0 10px;
    border: 0;
    border-radius: var(--r-md);
    background: transparent;
    color: var(--fg);
    font-size: var(--text-md);
    text-align: left;
  }
  .sec :global(svg) {
    color: var(--fg-2);
  }
  .sec:hover {
    background: var(--bg-hover);
  }
  .sec.on {
    background: var(--bg-selected);
    font-weight: var(--w-medium);
  }
  .sec.on :global(svg) {
    color: var(--fg);
  }
  .wrap {
    min-width: 0;
    overflow: auto;
    padding: var(--sp-6) var(--sp-6) var(--sp-10);
  }
  .content {
    max-width: 600px;
    margin: 0 auto;
    animation: fade-in var(--dur) var(--ease-out);
  }
  h1 {
    margin: 0 0 var(--sp-4);
    font-size: var(--text-2xl);
    font-weight: var(--w-semibold);
    letter-spacing: var(--tracking-tight);
  }
  h2 {
    margin: var(--sp-6) 0 7px 2px;
    font-size: var(--text-sm);
    font-weight: var(--w-regular);
    color: var(--fg-2);
  }
  h1 + h2 {
    margin-top: 0;
  }
  .danger-title {
    color: var(--danger);
  }
  .group {
    overflow: hidden;
    border-radius: var(--r-xl);
    background: var(--bg);
    box-shadow: inset 0 0 0 1px var(--border);
  }
  .group + .group {
    margin-top: var(--sp-3);
  }
  .row {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-4);
    min-height: 52px;
    padding: 9px var(--sp-3) 9px var(--sp-4);
    border: 0;
    background: transparent;
    color: var(--fg);
    text-align: left;
  }
  .row + .row {
    border-top: 1px solid var(--border);
  }
  .row.col {
    flex-direction: column;
    align-items: stretch;
    gap: var(--sp-3);
  }
  .row.link:hover {
    background: var(--bg-hover);
  }
  .row.link > :global(svg) {
    flex: none;
    color: var(--fg-3);
  }
  .text {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .text b {
    font-weight: var(--w-medium);
    color: var(--fg);
  }
  .text > span {
    font-size: var(--text-xs);
    color: var(--fg-2);
  }
  .text > span.bad {
    color: var(--danger);
  }
  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row > :global(.btn) {
    flex: none;
  }
  .pop {
    position: relative;
    flex: none;
    display: inline-flex;
    align-items: center;
  }
  .pop select {
    appearance: none;
    height: 28px;
    padding: 0 26px 0 10px;
    border: 0;
    border-radius: var(--r-md);
    background: var(--bg-elev);
    box-shadow: var(--shadow-sm);
    color: var(--fg);
    font-size: var(--text-md);
    font-weight: var(--w-medium);
  }
  .pop select:hover {
    background: color-mix(in srgb, var(--bg-elev) 95%, var(--fg));
  }
  .pop select:focus-visible {
    outline: none;
    box-shadow: var(--focus-ring);
  }
  .pop :global(.ud) {
    position: absolute;
    right: 10px;
    pointer-events: none;
    color: var(--fg-2);
  }
  .keys {
    padding: 3px 8px;
    border-radius: var(--r-sm);
    background: var(--bg-sunken);
    color: var(--fg-2);
    font-size: var(--text-sm);
    letter-spacing: 0.04em;
    white-space: nowrap;
  }
  .btn.danger-outline {
    background: transparent;
    color: var(--danger);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--danger) 45%, transparent);
  }
  .btn.danger-outline:hover {
    background: var(--danger-soft);
  }
  .foot {
    margin: 7px 2px 0;
    font-size: var(--text-xs);
    color: var(--fg-3);
  }
  .sharekey {
    padding: var(--sp-2) var(--sp-3);
    border-radius: var(--r-md);
    background: var(--bg-group);
    font-size: var(--text-xs);
    line-height: 1.5;
    color: var(--fg-2);
    word-break: break-all;
    max-height: 72px;
    overflow: hidden;
    mask-image: linear-gradient(to bottom, #000 70%, transparent);
  }
  .checkline {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    flex-wrap: wrap;
    font-size: var(--text-sm);
  }
  .grow {
    flex: 1;
  }
  .digits {
    font-size: var(--text-lg);
    color: var(--fg);
    letter-spacing: 0.04em;
  }
  .version {
    margin-top: var(--sp-8);
    text-align: center;
    font-size: var(--text-xs);
    line-height: 1.6;
  }
  .version .mono {
    word-break: break-all;
  }
</style>
