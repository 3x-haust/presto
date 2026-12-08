<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import Icon from '../components/Icon.svelte';
  import ItemIcon from '../components/ItemIcon.svelte';
  import Empty from '../components/Empty.svelte';
  import Menu, { type MenuEntry } from '../components/Menu.svelte';
  import Modal from '../components/Modal.svelte';
  import Strength from '../components/Strength.svelte';
  import TotpRing from '../components/TotpRing.svelte';
  import Start from './Start.svelte';
  import { api, openSite } from '../lib/api';
  import { fieldLabel, t, typeName, type Key } from '../lib/i18n';
  import { SENSITIVE, siteHost } from '../lib/kinds';
  import { app, copyField, issuesOf, once, refreshItems, startOpen, toast, toastError } from '../lib/state.svelte';
  import { ago, date, isMac, kb, tip, typingTarget } from '../lib/util';
  import type { Access, ActivityEntry, Detail, Problem } from '../lib/types';

  let { mode }: { mode: 'wide' | 'medium' | 'compact' } = $props();

  let item = $state<Detail | null>(null);
  let shown = $state<Record<string, string>>({});
  let totp = $state<{ code: string; left: number; period: number } | null>(null);
  let acts = $state<ActivityEntry[]>([]);
  let showRecords = $state(false);
  let confirmDelete = $state(false);
  let passkeyToDelete = $state<{ credentialId: string; rpId: string } | null>(null);
  let flash = $state<string | null>(null);
  let large = $state<{ value: string; held: boolean } | null>(null);
  let menu = $state<'more' | 'access' | null>(null);
  let moreBtn = $state<HTMLButtonElement>();
  let accessBtn = $state<HTMLButtonElement>();

  const PRIMARY: Record<string, string> = {
    card: 'card number',
    wifi: 'password',
    bank_account: 'account number',
    api_credential: 'secret',
    ssh_key: 'public key',
    software_license: 'license key',
    passport: 'passport number',
    driver_license: 'license number',
    national_id: 'resident registration number',
    health_insurance: 'member number',
    identity: 'email',
  };
  const ORDER: Problem[] = ['breached', 'reused', 'weak', 'expired', 'expiring', 'old', 'duplicate', 'no-site'];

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
        showRecords = false;
        large = null;
        menu = null;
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

  const usable = (label: string | null | undefined) => !!label && !!item?.fields.some((f) => f.label === label && !f.empty);
  const passwordField = $derived(item && usable(item.passwordLabel) ? item.passwordLabel : null);
  const userField = $derived(item && usable(item.usernameLabel) ? item.usernameLabel : null);
  const site = $derived(item?.sites[0] ?? null);
  const mainField = $derived.by(() => {
    if (!item) return null;
    if (item.type === 'login') return passwordField;
    const want = PRIMARY[item.type];
    return item.fields.find((f) => f.label.toLowerCase() === want && !f.empty)?.label ?? null;
  });
  const issue = $derived.by(() => {
    if (!item) return null;
    void app.findings;
    const list = issuesOf(item.id);
    return ORDER.map((p) => list.find((f) => f.problem === p)).find((f) => f) ?? null;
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

  let flashTimer: ReturnType<typeof setTimeout> | undefined;
  async function copy(field: string, key = field) {
    if (!item) return;
    if (await copyField(item.id, field)) {
      clearTimeout(flashTimer);
      flash = key;
      flashTimer = setTimeout(() => (flash = null), 1400);
    }
  }

  function openFill() {
    if (!item || !site) return;
    openSite(site);
    toast(t('detail.opened', { site: siteHost(site) }), 'info');
  }

  async function showLarge(held: boolean) {
    if (!item || !passwordField) return;
    try {
      const r = await api.itemReveal(item.id, passwordField);
      large = { value: r.value, held };
    } catch (e) {
      toastError(e);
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

  async function setAccess(v: Access | null) {
    if (!item) return;
    try {
      await api.itemSetAccess(item.id, v);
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

  function busy() {
    return !item || !!app.sheet || !!app.editing || app.prompts.length > 0 || app.page.kind !== 'items';
  }

  function command(name: string) {
    if (busy() || !item) return;
    once(name, () => {
      if (name === 'copy-password' && mainField) copy(mainField);
      else if (name === 'copy-username' && userField) copy(userField);
      else if (name === 'copy-code' && item?.totp) copy('totp');
      else if (name === 'open-fill') openFill();
      else if (name === 'edit') edit();
    });
  }

  let altTimer: ReturnType<typeof setTimeout> | undefined;

  function keys(e: KeyboardEvent) {
    if (e.key !== 'Alt') clearTimeout(altTimer);
    if (busy() || menu) return;
    if (typingTarget(e)) return;
    const cmd = isMac ? e.metaKey : e.ctrlKey;
    if (e.key === 'Alt' && !e.repeat && !cmd && !e.shiftKey && passwordField) {
      altTimer = setTimeout(() => showLarge(true), 450);
      return;
    }
    if (e.key === 'Escape' && large) {
      large = null;
      return;
    }
    if (!cmd) return;
    if (e.code === 'KeyE' && !e.shiftKey && !e.altKey) {
      e.preventDefault();
      command('edit');
    } else if (e.code === 'KeyC' && e.shiftKey && !e.altKey) {
      e.preventDefault();
      command('copy-username');
    } else if (e.code === 'KeyC' && e.altKey && !e.shiftKey) {
      e.preventDefault();
      command('copy-code');
    } else if (e.code === 'KeyC' && !e.shiftKey && !e.altKey && !window.getSelection()?.toString()) {
      e.preventDefault();
      command('copy-password');
    } else if (e.key === 'Enter') {
      e.preventDefault();
      command('open-fill');
    } else if (e.key === 'Backspace') {
      e.preventDefault();
      confirmDelete = true;
    }
  }

  function keyup(e: KeyboardEvent) {
    if (e.key === 'Alt') {
      clearTimeout(altTimer);
      if (large?.held) large = null;
    }
  }

  function nativeCopy(e: ClipboardEvent) {
    if (busy() || window.getSelection()?.toString() || typingTarget(e)) return;
    e.preventDefault();
    command('copy-password');
  }

  onMount(() => {
    const on = (e: Event) => command((e as CustomEvent<string>).detail);
    window.addEventListener('presto-command', on);
    return () => window.removeEventListener('presto-command', on);
  });

  const defaultAccess = $derived<Access>(item && SENSITIVE.includes(item.type) ? 'never' : (app.status?.agentDefault ?? 'unlocked'));
  const access = $derived<Access>(item?.accessSet ? item.access : defaultAccess);
  const accessItems = $derived<MenuEntry[]>(
    (['always', 'unlocked', 'never'] as Access[]).map((v) => ({
      label: t(`access.row.${v}` as Key),
      sub: t(`access.short.${v}` as Key),
      tag: v === defaultAccess ? t('access.isDefault') : undefined,
      checked: access === v,
      onselect: () => setAccess(v === defaultAccess ? null : v),
    })),
  );
  const moreItems = $derived<MenuEntry[]>([
    ...(passwordField ? [{ label: t('detail.largeType'), icon: 'textSize', kbd: isMac ? t('detail.largeHint') : '', onselect: () => showLarge(false) }] : []),
    ...(userField ? [{ label: t('keys.copyUser'), icon: 'user', kbd: kb('⇧⌘C'), onselect: () => command('copy-username') }] : []),
    ...(item?.totp ? [{ label: t('keys.copyCode'), icon: 'clock', kbd: kb('⌥⌘C'), onselect: () => command('copy-code') }] : []),
    ...(passwordField || userField || item?.totp ? (['sep'] as MenuEntry[]) : []),
    { label: t('detail.share'), icon: 'share', onselect: () => item && (app.sheet = { name: 'share', id: item.id, title: item.title }) },
    { label: `${t('common.delete')}…`, icon: 'trash', kbd: kb('⌘⌫'), danger: true, onselect: () => (confirmDelete = true) },
  ]);

  function actionText(a: string) {
    const k = `act.${a}`;
    return t(k as Key) === k ? a : t(k as Key);
  }

  function spaced(code: string) {
    return code.length === 6 ? `${code.slice(0, 3)} ${code.slice(3)}` : code;
  }

  function kindOf(c: string) {
    return /[0-9]/.test(c) ? 'n' : /[\p{L}]/u.test(c) ? '' : 's';
  }

  function fix() {
    edit();
  }
</script>

<svelte:window onkeydown={keys} onkeyup={keyup} oncopy={nativeCopy} />

<div class="bar drag">
  {#if mode === 'compact'}
    <button class="btn quiet" onclick={() => (app.compactPane = 'list')}><Icon name="chevronLeft" />{t('common.back')}</button>
  {/if}
  <span class="spacer"></span>
  {#if item}
    <button class="btn quiet icon" class:fav={item.favorite} onclick={favorite} title={item.favorite ? t('detail.unfavorite') : t('detail.favorite')} aria-label={t('detail.favorite')}>
      <Icon name={item.favorite ? 'starFill' : 'star'} />
    </button>
    <button class="btn quiet icon" bind:this={moreBtn} class:open={menu === 'more'} onclick={() => (menu = menu === 'more' ? null : 'more')} title={t('detail.more')} aria-label={t('detail.more')} aria-haspopup="menu">
      <Icon name="more" />
    </button>
    <button class="btn edit" onclick={edit} title={tip(t('common.edit'), '⌘E')}>{t('common.edit')}</button>
  {/if}
</div>

<div class="scroll">
  {#if !item}
    {#if startOpen()}
      <Start />
    {:else if app.items.length}
      <div class="pick">
        <Empty icon="key" tone="muted" title={t('detail.pick')} />
        <dl class="cheats">
          <dt>↑ ↓</dt><dd>{t('keys.move')}</dd>
          <dt>{kb('⌘C')}</dt><dd>{t('quick.copyPassword')}</dd>
          <dt>{kb('⇧⌘C')}</dt><dd>{t('keys.copyUser')}</dd>
          <dt>{kb('⌥⌘C')}</dt><dd>{t('keys.copyCode')}</dd>
          <dt>{kb('⌘↩')}</dt><dd>{t('detail.openFill')}</dd>
          <dt>{kb('⌘N')}</dt><dd>{t('nav.newItem')}</dd>
          <dt>{kb('⇧⌘Space')}</dt><dd>{t('keys.quick')}</dd>
        </dl>
      </div>
    {:else}
      <Empty icon="shieldCheck" tone="muted" title={t('detail.emptyVaultTitle')} body={t('detail.emptyVaultBody')} />
    {/if}
  {:else}
    {#key item.id}
      <article>
        {#if issue}
          <div class="issue" class:danger={issue.problem === 'breached' || issue.problem === 'reused' || issue.problem === 'weak'}>
            <Icon name="alert" size={14} />
            <span>{t(`issue.${issue.problem}` as Key)}</span>
            <button class="btn link" onclick={fix}>{t(issue.problem === 'no-site' ? 'issue.addSite' : ['weak', 'reused', 'breached', 'old'].includes(issue.problem) ? 'issue.change' : 'issue.fix')}</button>
          </div>
        {/if}

        <header class="hero">
          <ItemIcon type={item.type} title={item.title} sites={item.sites} size={52} />
          <div class="who">
            <h1 class="selectable">{item.title}</h1>
            <p class="faint">{typeName(item.type)}{item.folder ? ` · ${item.folder}` : ''}{site ? ` · ${siteHost(site)}` : ''}</p>
          </div>
        </header>

        {#if (item.type === 'login' && site) || mainField}
          <div class="actions">
            {#if item.type === 'login' && site}
              <button class="btn primary" onclick={() => command('open-fill')} title={tip(t('detail.openFill'), '⌘↩')}><Icon name="external" size={14} stroke={1.8} />{t('detail.openFill')}</button>
              {#if passwordField}
                <button class="btn" onclick={() => command('copy-password')} title={tip(t('quick.copyPassword'), '⌘C')}><Icon name="copy" size={14} />{t('quick.copyPassword')}</button>
              {/if}
            {:else if mainField}
              <button class="btn primary" onclick={() => command('copy-password')} title={tip(t('detail.copyField', { label: fieldLabel(mainField) }), '⌘C')}><Icon name="copy" size={14} stroke={1.8} />{t('detail.copyField', { label: fieldLabel(mainField) })}</button>
              {#if item.type === 'login' && userField}
                <button class="btn" onclick={() => command('copy-username')} title={tip(t('keys.copyUser'), '⇧⌘C')}>{t('keys.copyUser')}</button>
              {/if}
            {/if}
          </div>
        {/if}

        {#if item.fields.length || item.totp || item.passkeys.length || item.sites.length || item.notes}
          <div class="group">
            {#each item.fields as f (f.label)}
              {@const isShown = shown[f.label] !== undefined}
              <div class="field" class:flash={flash === f.label}>
                <button class="main" onclick={() => !f.empty && copy(f.label)} disabled={f.empty} title={f.empty ? '' : t('common.copy')}>
                  <span class="label">{fieldLabel(f.label)}</span>
                  {#if flash === f.label}
                    <span class="value done"><Icon name="check" size={13} stroke={2.2} />{t('common.copied')}</span>
                  {:else if f.secret}
                    {#if isShown}
                      <span class="value mono pw selectable">{#each Array.from(shown[f.label]) as c}<span class={kindOf(c)}>{c}</span>{/each}</span>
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
                    <button class="btn quiet icon eye" class:on={isShown} onclick={() => reveal(f.label)} title={isShown ? t('common.hide') : t('common.show')} aria-label={isShown ? t('common.hide') : t('common.show')}><Icon name={isShown ? 'eyeOff' : 'eye'} size={15} /></button>
                  {/if}
                  {#if !f.empty}
                    <button class="btn quiet icon hover" onclick={() => copy(f.label)} title={f.label === mainField ? tip(t('common.copy'), '⌘C') : f.label === userField ? tip(t('common.copy'), '⇧⌘C') : t('common.copy')} aria-label={t('common.copy')}><Icon name="copy" size={15} /></button>
                  {/if}
                </span>
              </div>
            {/each}
            {#if item.totp}
              <div class="field" class:flash={flash === 'totp'}>
                <button class="main" onclick={() => copy('totp')} title={tip(t('common.copy'), '⌥⌘C')}>
                  <span class="label">{t('detail.oneTime')}</span>
                  {#if flash === 'totp'}
                    <span class="value done"><Icon name="check" size={13} stroke={2.2} />{t('common.copied')}</span>
                  {:else}
                    <span class="value code mono">{totp ? spaced(totp.code) : '••• •••'}</span>
                  {/if}
                </button>
                <span class="tools">
                  {#if totp}<span class="left"><TotpRing left={totp.left} period={totp.period} size={16} />{totp.left}s</span>{/if}
                  <button class="btn quiet icon hover" onclick={() => copy('totp')} aria-label={t('common.copy')}><Icon name="copy" size={15} /></button>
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
                <button class="main" onclick={() => openSite(s)} title={t('detail.openSite')}>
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

        <div class="group">
          <div class="field">
            <button class="main pickrow" bind:this={accessBtn} class:open={menu === 'access'} onclick={() => (menu = menu === 'access' ? null : 'access')} aria-haspopup="menu">
              <span class="label"><Icon name="bot" size={15} />{t('detail.agentRow')}</span>
              <span class="value choice">{t(`access.row.${access}` as Key)}<Icon name="chevronDown" size={12} stroke={2} /></span>
            </button>
          </div>
        </div>

        <div class="records">
          <button class="disclose" onclick={() => (showRecords = !showRecords)} aria-expanded={showRecords}>
            <span class="chev" class:open={showRecords}><Icon name="chevronRight" size={12} stroke={2} /></span>
            <span>{t('detail.recordsRow', { date: date(item.updatedAt) })}</span>
          </button>
          {#if showRecords}
            <div class="more">
              {#if item.passwordLabel}
                <p class="section-title">{t('detail.history')}</p>
                {#if item.history.length === 0}
                  <p class="faint small">{t('detail.historyEmpty')}</p>
                {/if}
                {#each item.history as h, i}
                  {@const key = `history:${i}`}
                  <div class="hrow">
                    <span class="mono value">{shown[key] ?? '••••••••••'}</span>
                    <span class="faint small">{t('detail.until', { date: date(h.until) })}</span>
                    <button class="btn quiet icon" onclick={() => reveal(key)} aria-label={shown[key] ? t('common.hide') : t('common.show')}><Icon name={shown[key] ? 'eyeOff' : 'eye'} size={14} /></button>
                    <button class="btn quiet icon" onclick={() => copy(key)} aria-label={t('common.copy')}><Icon name="copy" size={14} /></button>
                  </div>
                {/each}
              {/if}
              <p class="section-title">{t('detail.activity')}</p>
              {#if acts.length === 0}
                <p class="faint small">{t('detail.activityEmpty')}</p>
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
              <p class="meta faint">{t('detail.updated', { date: date(item.updatedAt) })} · {t('detail.created', { date: date(item.createdAt) })}</p>
            </div>
          {/if}
        </div>
      </article>
    {/key}
  {/if}
</div>

{#if menu === 'more' && moreBtn}
  <Menu anchor={moreBtn} items={moreItems} align="end" onclose={() => (menu = null)} />
{/if}
{#if menu === 'access' && accessBtn && item}
  <Menu
    anchor={accessBtn}
    items={accessItems}
    align="end"
    width={300}
    note={`${t('detail.agentHint')}${SENSITIVE.includes(item.type) ? ` ${t('detail.agentSensitive')}` : ''}`}
    onclose={() => (menu = null)}
  />
{/if}

{#if large}
  <div class="large-backdrop" role="presentation" onclick={() => (large = null)}>
    <div class="large" role="dialog" aria-label={t('detail.largeType')}>
      {#each Array.from(large.value) as c, i}
        <span class="cell {kindOf(c)}"><b>{c}</b><i>{i + 1}</i></span>
      {/each}
    </div>
  </div>
{/if}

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
  .bar .edit {
    margin-left: var(--sp-2);
  }
  .bar :global(.btn.open) {
    background: var(--bg-press);
    color: var(--fg);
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
  .pick {
    height: 86%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--sp-2);
  }
  .pick :global(.empty) {
    padding-bottom: var(--sp-2);
  }
  .cheats {
    display: grid;
    grid-template-columns: auto auto;
    column-gap: var(--sp-4);
    row-gap: 6px;
    margin: 0;
    font-size: var(--text-sm);
  }
  .cheats dt {
    justify-self: end;
    color: var(--fg-2);
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.04em;
  }
  .cheats dd {
    margin: 0;
    color: var(--fg-3);
  }
  article {
    max-width: 600px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: var(--sp-4);
    animation: fade-in var(--dur) var(--ease-out);
  }
  .issue {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    min-height: 30px;
    padding: 0 var(--sp-1) 0 var(--sp-3);
    border-radius: var(--r-lg);
    background: var(--warn-soft);
    color: var(--warn);
    font-size: var(--text-sm);
  }
  .issue.danger {
    background: var(--danger-soft);
    color: var(--danger);
  }
  .issue span {
    flex: 1;
    min-width: 0;
    color: var(--fg);
  }
  .issue .btn.link {
    height: 24px;
    padding: 0 var(--sp-2);
    color: inherit;
    font-size: var(--text-sm);
    font-weight: var(--w-semibold);
  }
  .hero {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding-top: var(--sp-1);
  }
  .who {
    min-width: 0;
  }
  h1 {
    font-size: var(--text-2xl);
    font-weight: var(--w-semibold);
    letter-spacing: var(--tracking-tight);
    line-height: var(--lh-tight);
    word-break: break-word;
  }
  .hero p {
    margin-top: 3px;
    font-size: var(--text-sm);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sp-2);
    margin-top: calc(-1 * var(--sp-1));
  }
  .actions .btn {
    height: 28px;
    gap: 6px;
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
    transition: background var(--dur-slow) var(--ease);
  }
  .field + .field::before {
    content: '';
    position: absolute;
    top: 0;
    left: var(--sp-3);
    right: 0;
    border-top: 1px solid var(--border);
  }
  .field:has(> button.main:hover) {
    background: var(--bg-hover);
  }
  .field.flash,
  .field.flash:has(> button.main:hover) {
    background: var(--row-selected);
    transition-duration: var(--dur-fast);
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
  .main:disabled {
    opacity: 1;
  }
  .main.static {
    cursor: default;
  }
  .main .label {
    margin: 0;
    display: flex;
    align-items: center;
    gap: 6px;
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
  .value.done {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    color: var(--accent-text);
    font-weight: var(--w-medium);
    animation: fade-in var(--dur) var(--ease-out);
  }
  .pw .n {
    color: var(--pw-digit);
  }
  .pw .s {
    color: var(--pw-symbol);
  }
  .note {
    word-break: break-word;
    line-height: var(--lh);
  }
  .dots {
    overflow: hidden;
    letter-spacing: 0.08em;
    white-space: nowrap;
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
  .eye {
    color: var(--fg-3);
  }
  .eye.on {
    color: var(--fg);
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
  .pickrow {
    align-items: center;
  }
  .pickrow .label :global(svg) {
    color: var(--fg-3);
  }
  .choice {
    justify-self: end;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 2px 6px 2px 8px;
    margin: -2px -6px -2px 0;
    border-radius: var(--r-md);
    color: var(--fg);
    white-space: nowrap;
  }
  .choice :global(svg) {
    color: var(--fg-3);
  }
  .pickrow:hover .choice,
  .pickrow.open .choice {
    background: var(--bg-press);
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
  .records {
    margin-top: calc(-1 * var(--sp-1));
  }
  .disclose {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 22px;
    padding: 0 6px 0 2px;
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--fg-3);
    font-size: var(--text-xs);
  }
  .disclose:hover {
    color: var(--fg-2);
    background: var(--bg-hover);
  }
  .chev {
    display: flex;
    transition: transform var(--dur) var(--ease);
  }
  .chev.open {
    transform: rotate(90deg);
  }
  .more {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: var(--sp-1) 0 0 var(--sp-5);
    animation: fade-in var(--dur) var(--ease-out);
  }
  .more .section-title {
    padding: var(--sp-2) 0 2px;
  }
  .hrow {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    font-size: var(--text-sm);
  }
  .hrow .value {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    font-size: var(--text-sm);
  }
  .hrow :global(.btn.icon) {
    width: 22px;
    height: 22px;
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
    padding-top: var(--sp-2);
  }
  .large-backdrop {
    position: fixed;
    inset: 0;
    z-index: 70;
    display: grid;
    place-items: center;
    padding: var(--sp-6);
    background: var(--bg-backdrop);
    animation: fade-in var(--dur) var(--ease);
  }
  .large {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    max-width: min(760px, 100%);
    padding: var(--sp-5) var(--sp-6);
    border-radius: var(--r-2xl);
    background: var(--bg-elev);
    box-shadow: var(--shadow-lg);
    animation: pop var(--dur) var(--ease-out);
  }
  .cell {
    display: flex;
    flex-direction: column;
    align-items: center;
    width: 34px;
    padding: 2px 0;
  }
  .cell:nth-child(even) {
    background: var(--bg-group);
    border-radius: var(--r-sm);
  }
  .cell b {
    font-family: var(--font-mono);
    font-size: 30px;
    font-weight: var(--w-regular);
    line-height: 1.25;
  }
  .cell i {
    font-style: normal;
    font-size: var(--text-2xs);
    color: var(--fg-3);
  }
  .cell.n b {
    color: var(--pw-digit);
  }
  .cell.s b {
    color: var(--pw-symbol);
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
