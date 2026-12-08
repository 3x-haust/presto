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
  import { fieldLabel, t, type Key } from '../lib/i18n';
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
    { label: `${t('common.delete')}…`, icon: 'trash', kbd: kb('⌘⌫'), danger: true, onselect: () => (confirmDelete = true) },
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

<div class="bar">
  {#if mode === 'compact'}
    <button class="btn quiet back" onclick={() => (app.compactPane = 'list')}><Icon name="chevronLeft" />{t('common.back')}</button>
  {:else if item?.folder}
    <span class="where"><Icon name="folder" size={14} />{item.folder}</span>
  {/if}
  <span class="spacer"></span>
  {#if item}
    {#if item.type === 'login' && site}
      <button class="btn outline" onclick={() => command('open-fill')} title={tip(t('detail.openFill'), '⌘↩')}>{t('detail.openFill')}</button>
    {/if}
    <button class="btn quiet text" onclick={edit} title={tip(t('common.edit'), '⌘E')}><Icon name="edit" size={15} />{t('common.edit')}</button>
    <button class="btn quiet icon" class:fav={item.favorite} onclick={favorite} title={item.favorite ? t('detail.unfavorite') : t('detail.favorite')} aria-label={t('detail.favorite')} aria-pressed={item.favorite}>
      <Icon name={item.favorite ? 'starFill' : 'star'} />
    </button>
    <button class="btn quiet icon" bind:this={moreBtn} class:open={menu === 'more'} onclick={() => (menu = menu === 'more' ? null : 'more')} title={t('detail.more')} aria-label={t('detail.more')} aria-haspopup="menu">
      <Icon name="more" />
    </button>
  {/if}
</div>

{#snippet field(label: string, key: string, copyTitle: string)}
  {@const f = item?.fields.find((x) => x.label === label)}
  {#if f}
    {@const isShown = shown[f.label] !== undefined}
    <div class="field" class:flash={flash === key}>
      <button class="main" onclick={() => !f.empty && copy(f.label)} disabled={f.empty} title={f.empty ? '' : copyTitle}>
        <span class="label">{fieldLabel(f.label)}</span>
        {#if flash === key}
          <span class="value done"><Icon name="check" size={13} stroke={2.2} />{t('common.copied')}</span>
        {:else if f.secret}
          {#if isShown}
            <span class="value mono pw selectable">{#each Array.from(shown[f.label]) as c}<span class={kindOf(c)}>{c}</span>{/each}</span>
          {:else}
            <span class="value dots" class:empty={f.empty}>{f.empty ? '—' : '••••••••••'}</span>
          {/if}
        {:else}
          <span class="value selectable" class:empty={f.empty}>{f.value || '—'}</span>
        {/if}
      </button>
      {#if !f.empty}
        <span class="tools">
          {#if f.secret && f.strength != null}<Strength score={f.strength} />{/if}
          {#if f.secret}
            <button class="tool eye" class:on={isShown} onclick={() => reveal(f.label)} title={isShown ? t('common.hide') : t('common.show')} aria-label={isShown ? t('common.hide') : t('common.show')}><Icon name={isShown ? 'eyeOff' : 'eye'} size={15} /></button>
          {/if}
          <button class="tool" onclick={() => copy(f.label)} title={copyTitle} aria-label={t('common.copy')}><Icon name="copy" size={15} /></button>
        </span>
      {/if}
    </div>
  {/if}
{/snippet}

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
    {/if}
  {:else}
    {#key item.id}
      <article>
        <header class="hero">
          <ItemIcon type={item.type} title={item.title} sites={item.sites} size={64} />
          <h1 class="selectable">{item.title}</h1>
        </header>

        {#if issue}
          <div class="issue" class:danger={issue.problem === 'breached' || issue.problem === 'reused' || issue.problem === 'weak'}>
            <Icon name="alert" size={14} />
            <span>{t(`issue.${issue.problem}` as Key)}</span>
            <button class="btn link" onclick={fix}>{t(issue.problem === 'no-site' ? 'issue.addSite' : ['weak', 'reused', 'breached', 'old'].includes(issue.problem) ? 'issue.change' : 'issue.fix')}</button>
          </div>
        {/if}

        {#if item.fields.length || item.totp || item.passkeys.length}
          <section>
            <h2>{item.type === 'login' ? t('detail.login') : t('detail.details')}</h2>
            <div class="box">
              {#each item.fields as f (f.label)}
                {@render field(f.label, f.label, f.label === mainField ? tip(t('common.copy'), '⌘C') : f.label === userField ? tip(t('common.copy'), '⇧⌘C') : t('common.copy'))}
              {/each}
              {#if item.totp}
                <div class="field" class:flash={flash === 'totp'}>
                  <button class="main" onclick={() => copy('totp')} title={tip(t('common.copy'), '⌥⌘C')}>
                    <span class="label">{t('detail.oneTime')}</span>
                    {#if flash === 'totp'}
                      <span class="value done"><Icon name="check" size={13} stroke={2.2} />{t('common.copied')}</span>
                    {:else}
                      <span class="value code">
                        {#if totp}{@const [a, b] = halves(totp.code)}<span class="digits">{a}<i>•</i>{b}</span>{:else}<span class="digits">•••<i>•</i>•••</span>{/if}
                        {#if totp}<span class="ttl" class:low={totp.left <= 5}><TotpRing left={totp.left} period={totp.period} size={14} />{totp.left}</span>{/if}
                      </span>
                    {/if}
                  </button>
                  <span class="tools">
                    <button class="tool" onclick={() => copy('totp')} title={tip(t('common.copy'), '⌥⌘C')} aria-label={t('common.copy')}><Icon name="copy" size={15} /></button>
                  </span>
                </div>
              {/if}
              {#each item.passkeys as pk (pk.credentialId)}
                <div class="field">
                  <div class="main static">
                    <span class="label">{t('detail.passkey')}</span>
                    <span class="value">{t('detail.passkeyFor', { user: pk.userName || pk.displayName, site: pk.rpId })}</span>
                    <span class="sub">{t('detail.created', { date: date(pk.createdAt) })}</span>
                  </div>
                  <span class="tools">
                    <button class="tool" onclick={() => (passkeyToDelete = pk)} title={t('common.delete')} aria-label={t('common.delete')}><Icon name="trash" size={15} /></button>
                  </span>
                </div>
              {/each}
            </div>
          </section>
        {/if}

        {#if item.sites.length}
          <section>
            <h2>{t('detail.websites')}</h2>
            <div class="box">
              {#each item.sites as s}
                {@const [scheme, host, rest] = urlParts(s)}
                <div class="field site">
                  <button class="main" onclick={() => openSite(s)} title={t('detail.openSite')}>
                    <span class="value url"><span class="dim">{scheme}</span>{host}<span class="dim">{rest}</span></span>
                  </button>
                  <span class="tools">
                    <button class="tool" onclick={() => openSite(s)} title={t('detail.openSite')} aria-label={t('detail.openSite')}><Icon name="external" size={15} /></button>
                  </span>
                </div>
              {/each}
            </div>
          </section>
        {/if}

        {#if item.notes}
          <section>
            <h2>{t('detail.notes')}</h2>
            <div class="box">
              <p class="note selectable">{item.notes}</p>
            </div>
          </section>
        {/if}

        {#if item.tags.length}
          <section>
            <h2>{t('detail.tags')}</h2>
            <div class="tags">
              {#each item.tags as tg}
                <button class="chip" onclick={() => ((app.filter = { kind: 'tag', name: tg }), (app.compactPane = 'list'))}><Icon name="tag" size={12} />{tg}</button>
              {/each}
            </div>
          </section>
        {/if}

        <section>
          <h2>{t('detail.agent')}</h2>
          <div class="box">
            <button class="pickrow" bind:this={accessBtn} class:open={menu === 'access'} onclick={() => (menu = menu === 'access' ? null : 'access')} aria-haspopup="menu">
              <Icon name="bot" size={16} />
              <span class="text">
                <span>{t(`access.${access}` as Key)}</span>
                <span class="sub">{t(`access.short.${access}` as Key)}</span>
              </span>
              <span class="updown"><svg width="9" height="14" viewBox="0 0 9 14" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m1.5 5 3-3 3 3M1.5 9l3 3 3-3" /></svg></span>
            </button>
          </div>
        </section>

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
    height: var(--h-bar);
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 0 var(--sp-3) 0 var(--sp-4);
  }
  .bar .back {
    margin-left: calc(-1 * var(--sp-2));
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
    font-size: var(--text-sm);
    color: var(--fg-2);
    white-space: nowrap;
  }
  .where :global(svg) {
    color: var(--fg-3);
  }
  .spacer {
    flex: 1;
  }
  .btn.outline {
    height: 28px;
    margin-right: var(--sp-2);
    padding: 0 var(--sp-3);
    background: transparent;
    color: var(--accent-text);
    box-shadow: inset 0 0 0 1px var(--accent-press);
    font-weight: var(--w-semibold);
  }
  .btn.outline:hover {
    background: var(--accent-soft);
  }
  .btn.outline:active {
    background: color-mix(in srgb, var(--accent-soft) 70%, var(--accent));
  }
  .btn.text {
    height: 28px;
    gap: 5px;
    padding: 0 var(--sp-2);
    color: var(--fg);
  }
  .bar .btn.icon {
    width: 28px;
    height: 28px;
  }
  .fav {
    color: var(--star);
  }
  .fav:hover {
    color: var(--star);
  }
  .scroll {
    flex: 1;
    overflow: auto;
    padding: var(--sp-2) var(--sp-8) var(--sp-10);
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
    max-width: 640px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: var(--sp-5);
    animation: fade-in var(--dur) var(--ease-out);
  }
  .hero {
    display: flex;
    align-items: center;
    gap: var(--sp-5);
    padding: var(--sp-2) 0 var(--sp-1) var(--sp-1);
  }
  h1 {
    min-width: 0;
    font-size: var(--text-2xl);
    font-weight: var(--w-bold);
    letter-spacing: var(--tracking-tight);
    line-height: var(--lh-tight);
    word-break: break-word;
  }
  .issue {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    min-height: 34px;
    margin-bottom: calc(-1 * var(--sp-1));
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
  section h2 {
    margin: 0 0 6px 2px;
    font-size: var(--text-sm);
    font-weight: var(--w-semibold);
    color: var(--fg);
  }
  .box {
    overflow: hidden;
    border-radius: var(--r-xl);
    background: var(--bg);
    box-shadow: inset 0 0 0 1px var(--border);
  }
  .field {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--sp-1);
    min-height: 54px;
    padding-right: var(--sp-2);
    transition: background var(--dur-slow) var(--ease);
  }
  .field + .field {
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
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: flex-start;
    gap: 2px;
    padding: 9px var(--sp-2) 9px var(--sp-4);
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
    font-size: var(--text-sm);
    font-weight: var(--w-regular);
    color: var(--fg-2);
    line-height: 1.3;
  }
  .value {
    max-width: 100%;
    min-height: 20px;
    font-size: var(--text-lg);
    line-height: 20px;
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
  .sub {
    font-size: var(--text-xs);
    color: var(--fg-3);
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
    letter-spacing: 0.12em;
    white-space: nowrap;
    color: var(--fg);
  }
  .code {
    display: inline-flex;
    align-items: center;
    gap: var(--sp-2);
  }
  .digits {
    font-size: var(--text-lg);
    font-weight: var(--w-medium);
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.02em;
  }
  .digits i {
    padding: 0 6px;
    font-style: normal;
    color: var(--fg-3);
  }
  .ttl {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 20px;
    padding: 0 7px 0 4px;
    border-radius: var(--r-full);
    background: var(--bg-sunken);
    font-size: var(--text-xs);
    line-height: 1;
    color: var(--fg-2);
    font-variant-numeric: tabular-nums;
  }
  .ttl.low {
    color: var(--warn);
  }
  .url {
    color: var(--fg);
    font-size: var(--text-md);
  }
  .field.site {
    min-height: 44px;
  }
  .url .dim {
    color: var(--fg-3);
  }
  .note {
    padding: 12px var(--sp-4);
    font-size: var(--text-md);
    line-height: var(--lh);
    white-space: pre-wrap;
    word-break: break-word;
  }
  .small {
    font-size: var(--text-xs);
  }
  .tools {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .tools :global(.strength) {
    margin-right: var(--sp-2);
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
    color: var(--fg-3);
    opacity: 0.7;
    transition:
      opacity var(--dur-fast) var(--ease),
      color var(--dur-fast) var(--ease),
      background var(--dur-fast) var(--ease);
  }
  .field:hover .tool {
    opacity: 1;
    color: var(--fg-2);
  }
  .tool:hover,
  .field:hover .tool:hover {
    color: var(--fg);
    background: var(--bg-press);
  }
  .tool.on {
    opacity: 1;
    color: var(--fg);
  }
  .pickrow {
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    min-height: 54px;
    padding: 9px var(--sp-4);
    border: 0;
    background: transparent;
    color: var(--fg);
    text-align: left;
  }
  .pickrow > :global(svg) {
    color: var(--fg-2);
  }
  .pickrow:hover,
  .pickrow.open {
    background: var(--bg-hover);
  }
  .pickrow .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .pickrow .text > span:first-child {
    font-size: var(--text-md);
    font-weight: var(--w-medium);
  }
  .updown {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: var(--r-sm);
    color: var(--fg-2);
    box-shadow: inset 0 0 0 1px var(--border-strong);
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 24px;
    padding: 0 10px 0 8px;
    border: 0;
    border-radius: var(--r-full);
    background: var(--bg-sunken);
    color: var(--fg);
    font-size: var(--text-sm);
  }
  .chip :global(svg) {
    color: var(--fg-3);
  }
  .chip:hover {
    background: var(--bg-press);
  }
  .records {
    margin-top: calc(-1 * var(--sp-2));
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
      padding: var(--sp-2) var(--sp-4) var(--sp-8);
    }
  }
</style>
