<script lang="ts">
  import ImportFinder from '../components/ImportFinder.svelte';
  import { phone } from '../lib/platform';
  import { onMount, untrack } from 'svelte';
  import Icon from '../components/Icon.svelte';
  import Bunny from '../components/Bunny.svelte';
  import ItemIcon from '../components/ItemIcon.svelte';
  import Menu, { type MenuEntry } from '../components/Menu.svelte';
  import Modal from '../components/Modal.svelte';
  import Strength from '../components/Strength.svelte';
  import TotpRing from '../components/TotpRing.svelte';
  import { api, openSite } from '../lib/api';
  import { fieldLabel, t, type Key } from '../lib/i18n';
  import { SENSITIVE, siteHost } from '../lib/kinds';
  import { app, copyField, issuesOf, once, refreshItems, restoreItems, toast, toastError, trashItems } from '../lib/state.svelte';
  import { ago, date, isMac, kb, tip, typingTarget } from '../lib/util';
  import type { Access, ActivityEntry, Detail, Problem } from '../lib/types';

  let { mode }: { mode: 'wide' | 'medium' | 'compact' } = $props();

  let item = $state<Detail | null>(null);
  let shown = $state<Record<string, string>>({});
  let totp = $state<{ code: string; left: number; period: number } | null>(null);
  let acts = $state<ActivityEntry[]>([]);
  let showRecords = $state(false);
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
    if (item.trashedAt) {
      app.askDelete = [item.id];
      return;
    }
    if (mode === 'compact') app.compactPane = 'list';
    await trashItems([item.id]);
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
      remove();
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
      label: t(`access.${v}` as Key),
      sub: t(`access.short.${v}` as Key),
      tag: v === defaultAccess ? t('access.isDefault') : undefined,
      checked: access === v,
      onselect: () => setAccess(v === defaultAccess ? null : v),
    })),
  );
  const moreItems = $derived<MenuEntry[]>([
    ...(mainField ? [{ label: mainField === passwordField ? t('quick.copyPassword') : t('detail.copyField', { label: fieldLabel(mainField) }), icon: 'copy', kbd: kb('⌘C'), onselect: () => command('copy-password') }] : []),
    ...(userField ? [{ label: t('keys.copyUser'), icon: 'user', kbd: kb('⇧⌘C'), onselect: () => command('copy-username') }] : []),
    ...(item?.totp ? [{ label: t('keys.copyCode'), icon: 'clock', kbd: kb('⌥⌘C'), onselect: () => command('copy-code') }] : []),
    ...(passwordField ? [{ label: t('detail.largeType'), icon: 'textSize', kbd: isMac ? t('detail.largeHint') : '', onselect: () => showLarge(false) }] : []),
    ...(mainField || userField || item?.totp ? (['sep'] as MenuEntry[]) : []),
    { label: t('detail.share'), icon: 'share', onselect: () => item && (app.sheet = { name: 'share', id: item.id, title: item.title }) },
    { label: t('common.delete'), icon: 'trash', kbd: kb('⌘⌫'), danger: true, onselect: remove },
  ]);

  function actionText(a: string) {
    const k = `act.${a}`;
    return t(k as Key) === k ? a : t(k as Key);
  }

  function halves(code: string): [string, string] {
    const h = Math.ceil(code.length / 2);
    return [code.slice(0, h), code.slice(h)];
  }

  function urlParts(site: string): [string, string, string] {
    const m = site.match(/^([a-z][a-z0-9+.-]*:\/\/)?([^/?#]*)(.*)$/i);
    if (!m) return ['', site, ''];
    return [m[1] ?? '', m[2], m[3]];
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
    <button class="btn quiet back" onclick={() => (app.compactPane = 'list')}><Icon name="chevronLeft" />{t('common.back')}</button>
  {:else if item?.folder}
    <span class="where"><Icon name="folder" size={14} />{item.folder}</span>
  {/if}
  <span class="spacer"></span>
  {#if item?.trashedAt}
    <span class="left">{t('trash.left', { n: Math.max(1, 30 - Math.floor((Date.now() - item.trashedAt) / 86_400_000)) })}</span>
    <button class="btn" onclick={() => item && restoreItems([item.id])}>{t('trash.restore')}</button>
    <button class="btn quiet purge" onclick={remove}>{t('trash.purge')}</button>
  {:else if item}
    {#if item.type === 'login' && site && !phone}
      <button class="btn primary" onclick={() => command('open-fill')} title={tip(t('detail.openFill'), '⌘↩')}>{t('detail.openFill')}</button>
    {/if}
    <button class="btn" onclick={edit} title={tip(t('common.edit'), '⌘E')}>{t('common.edit')}</button>
    <span class="gap"></span>
    <button class="btn quiet icon" class:fav={item.favorite} onclick={favorite} title={item.favorite ? t('detail.unfavorite') : t('detail.favorite')} aria-label={t('detail.favorite')} aria-pressed={item.favorite}>
      <Icon name={item.favorite ? 'starFill' : 'star'} />
    </button>
    <button class="btn quiet icon" bind:this={moreBtn} class:open={menu === 'more'} onclick={() => (menu = menu === 'more' ? null : 'more')} title={t('detail.more')} aria-label={t('detail.more')} aria-haspopup="menu">
      <Icon name="more" />
    </button>
  {/if}
</div>

{#snippet label(text: string, key: string)}
  <span class="flabel" class:done={flash === key}>{flash === key ? t('common.copied') : text}</span>
{/snippet}

{#snippet field(f: Detail['fields'][number], copyTitle: string)}
  {@const isShown = shown[f.label] !== undefined}
  <div class="field" class:static={f.empty}>
    <button class="main" onclick={() => !f.empty && copy(f.label)} disabled={f.empty} title={f.empty ? '' : copyTitle}>
      {@render label(fieldLabel(f.label), f.label)}
      {#if f.secret && !f.empty}
        {#if isShown}
          <span class="value mono pw selectable">{#each Array.from(shown[f.label]) as c}<span class={kindOf(c)}>{c}</span>{/each}</span>
        {:else}
          <span class="value dots">••••••••••••</span>
        {/if}
      {:else}
        <span class="value selectable" class:empty={f.empty}>{f.value || '—'}</span>
      {/if}
    </button>
    {#if f.secret && !f.empty && f.strength != null}<span class="strength-at"><Strength score={f.strength} /></span>{/if}
    {#if !f.empty}
      <span class="tools">
        {#if f.secret}
          <button class="tool eye" class:on={isShown} onclick={() => reveal(f.label)} title={isShown ? t('common.hide') : t('common.show')} aria-label={isShown ? t('common.hide') : t('common.show')}><Icon name={isShown ? 'eyeOff' : 'eye'} size={15} /></button>
        {/if}
        <button class="tool" onclick={() => copy(f.label)} title={copyTitle} aria-label={t('common.copy')}><Icon name="copy" size={15} /></button>
      </span>
    {/if}
  </div>
{/snippet}

<div class="scroll">
  {#if !item}
    {#if app.items.length}
      <div class="none"><Bunny size={56} /><p>{t('detail.pick')}</p></div>
    {:else if mode !== 'compact'}
      <div class="welcome">
        <h2>{t('onb.importTitle')}</h2>
        <p>{t('onb.importBody')}</p>
        <ImportFinder onpick={(path) => (app.sheet = { name: 'import', path })} />
      </div>
    {/if}
  {:else}
    {#key item.id}
      <article>
        <header class="hero">
          <ItemIcon type={item.type} title={item.title} sites={item.sites} size={44} />
          <div class="titles">
            <h1 class="selectable">{item.title}</h1>
            {#if issue}
              <p class="issue" class:bad={issue.problem === 'breached' || issue.problem === 'reused' || issue.problem === 'weak'}>
                {t(`issue.${issue.problem}` as Key)} ·
                <button class="btn link" onclick={fix}>{t(issue.problem === 'no-site' ? 'issue.addSite' : ['weak', 'reused', 'breached', 'old'].includes(issue.problem) ? 'issue.change' : 'issue.fix')}</button>
              </p>
            {/if}
          </div>
        </header>

        {#if item.fields.length || item.totp || item.passkeys.length || item.sites.length}
          <div class="box">
            {#each item.fields as f (f.label)}
              {@render field(f, f.label === mainField ? tip(t('common.copy'), '⌘C') : f.label === userField ? tip(t('common.copy'), '⇧⌘C') : t('common.copy'))}
            {/each}
            {#if item.totp}
              <div class="field">
                <button class="main" onclick={() => copy('totp')} title={tip(t('common.copy'), '⌥⌘C')}>
                  {@render label(t('detail.oneTime'), 'totp')}
                  <span class="value code">
                    {#if totp}{@const [a, b] = halves(totp.code)}<span class="digits">{a}<i>•</i>{b}</span>{:else}<span class="digits">•••<i>•</i>•••</span>{/if}
                    {#if totp}<span class="ttl" class:low={totp.left <= 5}><TotpRing left={totp.left} period={totp.period} size={14} />{totp.left}</span>{/if}
                  </span>
                </button>
                <span class="tools">
                  <button class="tool" onclick={() => copy('totp')} title={tip(t('common.copy'), '⌥⌘C')} aria-label={t('common.copy')}><Icon name="copy" size={15} /></button>
                </span>
              </div>
            {/if}
            {#each item.passkeys as pk (pk.credentialId)}
              <div class="field static">
                <div class="main">
                  <span class="flabel">{t('detail.passkey')}</span>
                  <span class="value">{t('detail.passkeyFor', { user: pk.userName || pk.displayName, site: pk.rpId })}</span>
                  <span class="sub">{t('detail.created', { date: date(pk.createdAt) })}</span>
                </div>
                <span class="tools">
                  <button class="tool" onclick={() => (passkeyToDelete = pk)} title={t('common.delete')} aria-label={t('common.delete')}><Icon name="trash" size={15} /></button>
                </span>
              </div>
            {/each}
            {#each item.sites as s}
              {@const [, host, rest] = urlParts(s)}
              <div class="field">
                <button class="main" onclick={() => openSite(s)} title={t('detail.openSite')}>
                  <span class="flabel">{t('detail.website')}</span>
                  <span class="value url">{host}<span class="dim">{rest}</span></span>
                </button>
                <span class="tools">
                  <button class="tool" onclick={() => openSite(s)} title={t('detail.openSite')} aria-label={t('detail.openSite')}><Icon name="external" size={15} /></button>
                </span>
              </div>
            {/each}
          </div>
        {/if}

        {#if item.notes}
          <div class="box">
            <div class="field static">
              <div class="main">
                <span class="flabel">{t('detail.notes')}</span>
                <p class="note selectable">{item.notes}</p>
              </div>
            </div>
          </div>
        {/if}

        {#if !phone}
        <div class="box">
          <button class="field pick" bind:this={accessBtn} class:open={menu === 'access'} onclick={() => (menu = menu === 'access' ? null : 'access')} aria-haspopup="menu">
            <span class="main">
              <span class="flabel">{t('detail.agent')}</span>
              <span class="value small">{t(`access.${access}` as Key)}</span>
            </span>
            <span class="updown"><Icon name="chevronDown" size={12} stroke={2} /></span>
          </button>
        </div>
        {/if}

        {#if item.tags.length}
          <div class="tags">
            {#each item.tags as tg}
              <button class="chip" onclick={() => ((app.filter = { kind: 'tag', name: tg }), (app.compactPane = 'list'))}>{tg}</button>
            {/each}
          </div>
        {/if}

        <div class="records">
          <button class="disclose" onclick={() => (showRecords = !showRecords)} aria-expanded={showRecords}>
            <span class="chev" class:open={showRecords}><Icon name="chevronRight" size={11} stroke={2.2} /></span>
            <span>{t('detail.recordsRow', { date: date(item.updatedAt) })}</span>
          </button>
          {#if showRecords}
            <div class="more">
              {#if item.passwordLabel}
                <p class="section-title">{t('detail.history')}</p>
                {#if item.history.length === 0}
                  <p class="small muted">{t('detail.historyEmpty')}</p>
                {/if}
                {#each item.history as h, i}
                  {@const key = `history:${i}`}
                  <div class="hrow">
                    <span class="mono value">{shown[key] ?? '••••••••••'}</span>
                    <span class="small muted">{t('detail.until', { date: date(h.until) })}</span>
                    <button class="btn quiet icon" onclick={() => reveal(key)} aria-label={shown[key] ? t('common.hide') : t('common.show')}><Icon name={shown[key] ? 'eyeOff' : 'eye'} size={14} /></button>
                    <button class="btn quiet icon" onclick={() => copy(key)} aria-label={t('common.copy')}><Icon name="copy" size={14} /></button>
                  </div>
                {/each}
              {/if}
              <p class="section-title">{t('detail.activity')}</p>
              {#if acts.length === 0}
                <p class="small muted">{t('detail.activityEmpty')}</p>
              {:else}
                <ul class="acts">
                  {#each acts as a}
                    <li>
                      <span class="what">{actionText(a.action)}{a.by !== 'you' ? ` · ${a.by}` : ''}{a.why ? ` · ${a.why}` : ''}</span>
                      <span class="muted">{ago(a.at)}</span>
                    </li>
                  {/each}
                </ul>
              {/if}
              <p class="meta muted">{t('detail.updated', { date: date(item.updatedAt) })} · {t('detail.created', { date: date(item.createdAt) })}</p>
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
    width={260}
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

{#if passkeyToDelete}
  <Modal title={t('detail.passkeyDeleteTitle')} onclose={() => (passkeyToDelete = null)} width={380}>
    <p>{t('detail.passkeyDeleteBody', { site: passkeyToDelete.rpId })}</p>
    {#snippet footer()}
      <button class="btn" onclick={() => (passkeyToDelete = null)}>{t('common.cancel')}</button>
      <button class="btn danger" onclick={removePasskey}>{t('common.delete')}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .welcome {
    max-width: 480px;
    margin: 0 auto;
    padding: var(--sp-12) var(--sp-6);
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
  }
  .welcome h2 {
    font-family: var(--font-display);
    font-size: var(--text-2xl);
    font-weight: var(--w-bold);
    letter-spacing: var(--tracking-display);
  }
  .welcome p {
    margin-bottom: var(--sp-5);
    color: var(--fg-2);
    font-size: 15px;
  }
  .bar {
    flex: none;
    height: var(--h-titlebar);
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: 0 var(--sp-3) 0 var(--sp-4);
  }
  :global(.inset.compact) .bar {
    padding-left: 80px;
  }
  .bar :global(.btn) {
    -webkit-app-region: no-drag;
  }
  .bar .back {
    margin-left: calc(-1 * var(--sp-2));
    padding: 0 var(--sp-2) 0 var(--sp-1);
  }
  .bar :global(.btn.open) {
    background: var(--bg-press);
    color: var(--fg);
  }
  .where {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    font-size: var(--text-md);
    color: var(--fg-2);
    white-space: nowrap;
  }
  .spacer {
    flex: 1;
  }
  .gap {
    width: var(--sp-1);
  }
  .bar .btn.icon {
    margin-left: -4px;
  }
  .fav,
  .fav:hover {
    color: var(--fg);
  }
  .scroll {
    flex: 1;
    overflow: auto;
    padding: var(--sp-5) var(--sp-6) var(--sp-10);
  }
  .none {
    height: 80%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--sp-3);
    font-size: var(--text-lg);
    font-weight: var(--w-medium);
    color: var(--fg-3);
  }
  .none :global(.bunny) {
    opacity: 0.9;
  }
  article {
    max-width: 560px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
  }
  .hero {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    margin-bottom: var(--sp-1);
  }
  .titles {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  h1 {
    font-size: var(--text-title);
    font-weight: var(--w-semibold);
    line-height: var(--lh-tight);
    word-break: break-word;
  }
  .issue {
    font-size: var(--text-md);
    color: var(--warn);
  }
  .issue.bad {
    color: var(--danger);
  }
  .issue .btn.link {
    color: var(--fg);
    font-size: inherit;
    text-decoration: underline;
    text-underline-offset: 2px;
  }
  .box {
    border-radius: var(--r-xl);
    box-shadow: inset 0 0 0 1px var(--border);
  }
  .field {
    position: relative;
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--sp-1);
    min-height: 48px;
    padding: 0 var(--sp-3) 0 0;
    border: 0;
    background: transparent;
    color: var(--fg);
    text-align: left;
  }
  .field + .field::before {
    content: '';
    position: absolute;
    top: 0;
    left: var(--sp-3);
    right: 0;
    border-top: 1px solid var(--border);
  }
  .main {
    flex: 1;
    min-width: 0;
    align-self: stretch;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: flex-start;
    gap: 2px;
    padding: 8px var(--sp-2) 8px var(--sp-3);
    border: 0;
    background: transparent;
    text-align: left;
    color: var(--fg);
  }
  .main:disabled {
    opacity: 1;
  }
  .field:has(.tools) .main {
    padding-right: 76px;
  }
  .field:has(.strength-at) .main {
    padding-right: var(--sp-2);
  }
  .flabel {
    font-size: var(--text-xs);
    color: var(--fg-2);
    line-height: 15px;
  }
  .flabel.done {
    color: var(--fg);
    font-weight: var(--w-medium);
  }
  .value {
    max-width: 100%;
    font-size: var(--text-md);
    line-height: 19px;
    white-space: pre-wrap;
    word-break: break-all;
  }
  .value.small {
    font-size: var(--text-sm);
  }
  .value.empty {
    color: var(--fg-3);
  }
  .sub {
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .pw {
    font-size: var(--text-md);
  }
  .pw .n {
    color: var(--pw-digit);
  }
  .pw .s {
    color: var(--pw-symbol);
  }
  .dots {
    overflow: hidden;
    letter-spacing: 0.08em;
    white-space: nowrap;
  }
  .code {
    display: inline-flex;
    align-items: center;
    gap: var(--sp-3);
  }
  .digits {
    font-size: var(--text-lg);
    font-weight: var(--w-medium);
    font-variant-numeric: tabular-nums;
  }
  .digits i {
    padding: 0 6px;
    font-style: normal;
    color: var(--fg-3);
  }
  .ttl {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: var(--text-sm);
    color: var(--fg-2);
    font-variant-numeric: tabular-nums;
  }
  .ttl.low {
    color: var(--warn);
  }
  .url .dim {
    color: var(--fg-2);
  }
  .note {
    font-size: var(--text-md);
    line-height: var(--lh);
    white-space: pre-wrap;
    word-break: break-word;
  }
  .tools {
    position: absolute;
    top: 50%;
    right: var(--sp-3);
    display: flex;
    align-items: center;
    gap: 2px;
    transform: translateY(-50%);
  }
  .strength-at {
    flex: none;
    padding-right: var(--sp-1);
    transition: opacity var(--dur-fast) var(--ease);
  }
  .field:hover .strength-at,
  .field:focus-within .strength-at,
  .field:has(.tool.on) .strength-at {
    opacity: 0;
  }
  .field:has(.tool.on) .tool {
    opacity: 1;
  }
  .tool {
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    padding: 0;
    border: 0;
    border-radius: var(--r-md);
    background: transparent;
    color: var(--fg-2);
    opacity: 0;
    transition: opacity var(--dur-fast) var(--ease);
  }
  .field:hover .tool,
  .tool:focus-visible,
  .tool.on {
    opacity: 1;
  }
  @media (hover: none) {
    .tool {
      opacity: 1;
      width: 36px;
      height: 36px;
    }
    .strength-at {
      display: none;
    }
  }
  .tool:hover {
    color: var(--fg);
    background: var(--bg-hover);
  }
  .field:not(.static):hover {
    background: var(--bg-hover);
  }
  .box > .field:first-child {
    border-top-left-radius: var(--r-xl);
    border-top-right-radius: var(--r-xl);
  }
  .box > .field:last-child {
    border-bottom-left-radius: var(--r-xl);
    border-bottom-right-radius: var(--r-xl);
  }
  .field.pick.open {
    background: var(--bg-hover);
  }
  .updown {
    display: flex;
    color: var(--fg-2);
    padding-right: var(--sp-1);
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    height: 24px;
    padding: 0 var(--sp-2);
    border: 0;
    border-radius: var(--r-md);
    background: transparent;
    box-shadow: inset 0 0 0 1px var(--border-strong);
    color: var(--fg-2);
    font-size: var(--text-sm);
  }
  .chip:hover {
    color: var(--fg);
    background: var(--bg-hover);
  }
  .records {
    margin-top: var(--sp-1);
  }
  .disclose {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 22px;
    padding: 0 6px 0 2px;
    margin-left: -2px;
    border: 0;
    border-radius: var(--r-md);
    background: transparent;
    color: var(--fg-2);
    font-size: var(--text-sm);
  }
  .disclose:hover {
    color: var(--fg);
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
    gap: 4px;
    padding: var(--sp-2) 0 0 var(--sp-4);
  }
  .more .section-title {
    padding-top: var(--sp-2);
  }
  .small {
    font-size: var(--text-sm);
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
    width: 24px;
    height: 24px;
  }
  .acts {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .acts li {
    display: flex;
    gap: var(--sp-3);
    padding: 2px 0;
    font-size: var(--text-sm);
  }
  .acts .what {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .meta {
    font-size: var(--text-sm);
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
  }
  .large {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    max-width: min(760px, 100%);
    padding: var(--sp-6);
    border-radius: var(--r-xl);
    background: var(--bg-elev);
    box-shadow: var(--shadow-lg);
  }
  .cell {
    display: flex;
    flex-direction: column;
    align-items: center;
    width: 36px;
    padding: 2px 0;
  }
  .cell:nth-child(even) {
    background: var(--bg-sunken);
    border-radius: var(--r-md);
  }
  .cell b {
    font-family: var(--font-mono);
    font-size: 30px;
    font-weight: var(--w-regular);
    line-height: 1.25;
  }
  .cell i {
    font-style: normal;
    font-size: var(--text-xs);
    color: var(--fg-2);
  }
  .cell.n b {
    color: var(--pw-digit);
  }
  .cell.s b {
    color: var(--pw-symbol);
  }
  @media (max-width: 640px) {
    .scroll {
      padding: var(--sp-4) var(--sp-4) var(--sp-8);
    }
  }
  .left {
    margin-right: var(--sp-2);
    font-size: var(--text-sm);
    color: var(--fg-2);
  }
  .purge {
    color: var(--danger);
  }
</style>
