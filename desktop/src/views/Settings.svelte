<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import Switch from '../components/Switch.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Modal from '../components/Modal.svelte';
  import PasswordInput from '../components/PasswordInput.svelte';
  import { api, failOf, pickFile, pickFolder } from '../lib/api';
  import { errorText, t, type Key } from '../lib/i18n';
  import { app, copyValue, refreshStatus, toast, toastError } from '../lib/state.svelte';
  import { ago, isMac } from '../lib/util';

  let { section }: { section?: string } = $props();

  const SECTIONS = ['general', 'security', 'agents', 'sync', 'sharing', 'data'] as const;
  const LOCKS: [number, Key][] = [
    [15, 'set.lock15m'],
    [60, 'set.lock1h'],
    [240, 'set.lock4h'],
    [480, 'set.lock8h'],
    [1440, 'set.lock1d'],
    [10080, 'set.lock1w'],
    [0, 'set.lockNever'],
  ];

  let scroller = $state<HTMLElement>();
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
    if (section) jump(section);
  });

  $effect(() => {
    if (app.status && !app.status.locked && !shareKey) api.shareKey().then((r) => (shareKey = r)).catch(() => {});
  });

  let pinned = 0;

  function jump(id: string, smooth = false) {
    pinned = Date.now() + 800;
    document.getElementById(`set-${id}`)?.scrollIntoView({ behavior: smooth ? 'smooth' : 'auto', block: 'start' });
    current = id;
  }

  function onScroll() {
    if (!scroller || Date.now() < pinned) return;
    const top = scroller.getBoundingClientRect().top;
    let best: string = SECTIONS[0];
    for (const id of SECTIONS) {
      const el = document.getElementById(`set-${id}`);
      if (el && el.getBoundingClientRect().top - top <= 140) best = id;
    }
    if (scroller.scrollTop + scroller.clientHeight >= scroller.scrollHeight - 4) best = SECTIONS[SECTIONS.length - 1];
    current = best;
  }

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

<div class="wrap" bind:this={scroller} onscroll={onScroll}>
  <header>
    <h1>{t('set.title')}</h1>
    <div class="tabs" role="tablist">
      {#each SECTIONS as id}
        <button role="tab" aria-selected={current === id} class:on={current === id} onclick={() => jump(id, true)}>{t(`set.${id}` as Key)}</button>
      {/each}
    </div>
  </header>

  {#if s}
    <section id="set-general">
      <h2>{t('set.general')}</h2>
      <div class="card">
        <div class="row col">
          <div class="text"><b>{t('set.autoLock')}</b><span>{t('set.autoLockHint')}</span></div>
          <select class="input select" value={s.autoLockMinutes} onchange={(e) => run(() => api.setAutoLock(Number((e.target as HTMLSelectElement).value)))}>
            {#each LOCKS as [m, k]}<option value={m}>{t(k)}</option>{/each}
          </select>
        </div>
        <p class="note"><Icon name="moon" size={13} />{t('set.lockAlso')}</p>
        <div class="row">
          <div class="text"><b>{t('set.quick')}</b><span>{t('set.quickHint')}</span></div>
          <span class="kbd big">{shortcut}</span>
        </div>
      </div>
    </section>

    <section id="set-security">
      <h2>{t('set.security')}</h2>
      <div class="card">
        <div class="row">
          <div class="text">
            <b><Icon name="fingerprint" size={15} />{t('set.touchId')}</b>
            <span>{s.biometric.available ? t('set.touchIdHint') : t('set.touchIdNone')}</span>
          </div>
          <Switch checked={s.biometric.enabled} disabled={!s.biometric.available} label={t('set.touchId')} onchange={touchId} />
        </div>
        {#if s.biometric.enabled}
          <div class="row col">
            <div class="text"><b>{t('set.verify')}</b><span>{t('set.verifyHint')}</span></div>
            <Segmented
              size="sm"
              value={s.biometric.verifyDays}
              onchange={(v) => run(() => api.setVerifyDays(v))}
              options={[
                { value: 0, label: t('set.verifyOff') },
                { value: 14, label: t('set.verifyDays', { n: 14 }) },
                { value: 30, label: t('set.verifyDays', { n: 30 }) },
                { value: 90, label: t('set.verifyDays', { n: 90 }) },
              ]}
            />
          </div>
        {/if}
        <div class="row">
          <div class="text"><b>{t('set.changePassword')}</b><span>{t('set.changePasswordHint')}</span></div>
          <button class="btn" onclick={() => (app.sheet = { name: 'change-password' })}>{t('set.change')}</button>
        </div>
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
    </section>

    <section id="set-agents">
      <h2>{t('set.agents')}</h2>
      <div class="card">
        <div class="row col">
          <div class="text"><b><Icon name="bot" size={15} />{t('set.agentDefault')}</b><span>{t('set.agentDefaultHint')}</span></div>
          <Segmented
            size="sm"
            value={s.agentDefault}
            onchange={(v) => run(() => api.setAgentDefault(v))}
            options={[
              { value: 'always', label: t('access.always') },
              { value: 'unlocked', label: t('access.unlocked') },
              { value: 'never', label: t('access.never') },
            ]}
          />
          <p class="hint">{t(`access.${s.agentDefault}Hint` as Key)}</p>
        </div>
        <div class="row">
          <div class="text"><b>{t('set.alwaysLocked')}</b><span>{t('set.alwaysLockedHint')}</span></div>
          <Switch checked={s.alwaysWhileLocked} label={t('set.alwaysLocked')} onchange={always} />
        </div>
        <p class="note"><Icon name="card" size={13} />{t('set.agentSensitive')}</p>
        <div class="row">
          <button class="btn link" onclick={() => (app.page = { kind: 'activity' })}>{t('set.agentActivity')}<Icon name="chevronRight" size={14} /></button>
        </div>
      </div>
    </section>

    <section id="set-sync">
      <h2>{t('set.sync')}</h2>
      <div class="card">
        <div class="row col">
          <div class="text"><b><Icon name="cloud" size={15} />{t('set.syncTitle')}</b><span>{t('set.syncHint')}</span></div>
          {#if s.sync}
            <div class="syncbox">
              <span class="dot" class:ok={s.lastSync?.ok !== false} class:bad={s.lastSync?.ok === false}></span>
              <div class="text">
                <span class="faint">{t('set.syncOn')}</span>
                <span class="mono path">{s.sync}</span>
              </div>
            </div>
            {#if s.lastSync}
              {#if s.lastSync.ok}
                <p class="hint">{t('set.syncLast', { when: ago(s.lastSync.at), n: s.lastSync.devices ?? 1 })}</p>
              {:else}
                <p class="error-text">{t('set.syncFailed', { error: s.lastSync.error ?? '' })}</p>
              {/if}
            {/if}
            <div class="btns">
              <button class="btn" disabled={syncBusy} onclick={syncNow}><Icon name="refresh" />{t('set.syncNow')}</button>
              <button class="btn" disabled={syncBusy} onclick={chooseSync}>{t('set.syncChange')}</button>
              <button class="btn quiet" disabled={syncBusy} onclick={() => run(() => api.syncOff())}>{t('set.syncStop')}</button>
            </div>
          {:else}
            <p class="faint">{t('set.syncOff')}</p>
            <div class="btns"><button class="btn primary" disabled={syncBusy} onclick={chooseSync}><Icon name="folder" />{t('set.syncChoose')}</button></div>
          {/if}
        </div>
      </div>
    </section>

    <section id="set-sharing">
      <h2>{t('set.sharing')}</h2>
      <div class="card">
        <div class="row col">
          <div class="text"><b><Icon name="share" size={15} />{t('set.shareKey')}</b><span>{t('set.shareKeyHint')}</span></div>
          {#if shareKey}
            <div class="sharekey mono selectable">{shareKey.key}</div>
            <div class="checkline">
              <div class="text"><span class="faint">{t('set.shareCheck')}</span><span class="digits mono">{shareKey.check}</span></div>
              <button class="btn" onclick={() => copyValue(shareKey!.key, false)}><Icon name="copy" />{t('set.shareCopy')}</button>
            </div>
          {/if}
        </div>
        <div class="row">
          <button class="btn" onclick={openShare}><Icon name="download" />{t('set.openShare')}</button>
        </div>
      </div>
    </section>

    <section id="set-data">
      <h2>{t('set.data')}</h2>
      <div class="card">
        <div class="row">
          <div class="text"><b>{t('set.import')}</b><span>{t('set.importHint')}</span></div>
          <button class="btn" onclick={() => (app.sheet = { name: 'import' })}><Icon name="download" />{t('set.import')}</button>
        </div>
        <div class="row">
          <div class="text"><b>{t('set.export')}</b><span>{t('set.exportHint')}</span></div>
          <button class="btn" onclick={() => (app.sheet = { name: 'export' })}><Icon name="upload" />{t('set.export')}</button>
        </div>
      </div>

      <h2 class="danger-title">{t('set.danger')}</h2>
      <div class="card">
        <div class="row">
          <div class="text"><b>{t('set.reset')}</b><span>{t('set.resetHint')}</span></div>
          <button class="btn danger" onclick={() => (app.sheet = { name: 'reset' })}>{t('set.reset')}</button>
        </div>
      </div>
    </section>

    <p class="version faint">{t('set.version', { v: __APP_VERSION__ })}<br /><span class="mono">{s.vaultPath}</span></p>
  {/if}
</div>

{#if alwaysAsk}
  <Modal title={t('set.alwaysLocked')} icon="lock" onclose={() => ((alwaysAsk = false), (alwaysPw = ''))} width={400}>
    <p>{t('set.alwaysLockedConfirm')}</p>
    <PasswordInput bind:value={alwaysPw} autofocus onenter={alwaysConfirm} invalid={!!alwaysError} />
    {#if alwaysError}<p class="error-text">{alwaysError}</p>{/if}
    {#snippet footer()}
      <button class="btn" onclick={() => ((alwaysAsk = false), (alwaysPw = ''))}>{t('common.cancel')}</button>
      <button class="btn primary" disabled={!alwaysPw} onclick={alwaysConfirm}>{t('common.on')}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .wrap {
    flex: 1;
    overflow: auto;
    padding: var(--h-titlebar) var(--sp-6) var(--sp-10);
  }
  :global(.page .pagebar) + .wrap {
    padding-top: 0;
  }
  .wrap > * {
    max-width: 640px;
    margin-left: auto;
    margin-right: auto;
  }
  header {
    position: sticky;
    top: calc(-1 * var(--h-titlebar));
    z-index: 2;
    padding: 0 0 var(--sp-3);
    background: var(--bg);
    box-shadow: 0 0 0 6px var(--bg);
  }
  h1 {
    font-size: var(--text-2xl);
    font-weight: var(--w-semibold);
    letter-spacing: var(--tracking-tight);
    margin-bottom: var(--sp-3);
  }
  .tabs {
    display: flex;
    gap: var(--sp-1);
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tabs button {
    flex: none;
    height: 28px;
    padding: 0 var(--sp-3);
    border: 0;
    border-radius: var(--r-full);
    background: transparent;
    color: var(--fg-2);
    font-size: var(--text-sm);
    font-weight: var(--w-medium);
    transition: all var(--dur-fast) var(--ease);
  }
  .tabs button:hover {
    color: var(--fg);
    background: var(--bg-hover);
  }
  .tabs button.on {
    background: var(--bg-selected);
    color: var(--fg);
  }
  section {
    padding-top: var(--sp-4);
    scroll-margin-top: 96px;
  }
  h2 {
    margin: 0 0 6px var(--sp-1);
    font-size: var(--text-sm);
    font-weight: var(--w-semibold);
    color: var(--fg-2);
  }
  .danger-title {
    margin-top: var(--sp-5);
    color: var(--danger);
  }
  .card {
    overflow: hidden;
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-4);
    min-height: 44px;
    padding: 10px var(--sp-3);
  }
  .row.col {
    flex-direction: column;
    align-items: stretch;
    gap: var(--sp-2);
  }
  .row.col > :global(.seg) {
    align-self: flex-start;
    max-width: 100%;
    overflow-x: auto;
  }
  .row + .row,
  .note + .row,
  .row + .note {
    border-top: 1px solid var(--border);
  }
  .text {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .text b {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    font-weight: var(--w-medium);
    color: var(--fg);
  }
  .text b :global(svg) {
    color: var(--fg-3);
  }
  .text > span {
    font-size: var(--text-xs);
    color: var(--fg-2);
  }
  .select {
    align-self: flex-start;
    width: auto;
    min-width: 180px;
  }
  .note {
    display: flex;
    align-items: flex-start;
    gap: var(--sp-2);
    padding: var(--sp-2) var(--sp-3);
    font-size: var(--text-xs);
    color: var(--fg-2);
  }
  .note :global(svg) {
    flex: none;
    margin-top: 2px;
  }
  .kbd.big {
    padding: 2px var(--sp-2);
    font-size: var(--text-sm);
    white-space: nowrap;
  }
  .hint {
    margin: 0;
  }
  .syncbox {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: var(--sp-2) var(--sp-3);
    border-radius: var(--r-md);
    background: var(--bg);
    box-shadow: 0 0 0 1px var(--border);
  }
  .syncbox .dot.ok {
    color: var(--accent-press);
  }
  .syncbox .dot.bad {
    color: var(--danger);
  }
  .path {
    font-size: var(--text-sm);
    color: var(--fg) !important;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .btns {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sp-2);
  }
  .sharekey {
    padding: var(--sp-2) var(--sp-3);
    border-radius: var(--r-md);
    background: var(--bg);
    box-shadow: 0 0 0 1px var(--border);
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
    justify-content: space-between;
    gap: var(--sp-3);
    flex-wrap: wrap;
  }
  .digits {
    font-size: var(--text-lg);
    color: var(--fg) !important;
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
