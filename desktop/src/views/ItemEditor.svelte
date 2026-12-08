<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import ItemIcon from '../components/ItemIcon.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Strength from '../components/Strength.svelte';
  import GeneratorPanel from '../components/GeneratorPanel.svelte';
  import { api, failOf } from '../lib/api';
  import { errorText, fieldLabel, has, t, typeName, type Key } from '../lib/i18n';
  import { SENSITIVE, SITE_KINDS } from '../lib/kinds';
  import { app, refreshItems, toastError } from '../lib/state.svelte';
  import { cmdKey, mod } from '../lib/util';
  import type { Draft } from '../lib/types';

  let { mode }: { mode: 'wide' | 'medium' | 'compact' } = $props();

  const editing = app.editing!;
  let d = $state<Draft | null>(null);
  let shown = $state<Record<number, boolean>>({});
  let scores = $state<Record<number, number>>({});
  let genFor = $state<number | null>(null);
  let tagText = $state('');
  let errors = $state<{ title?: string; totp?: string; other?: string }>({});
  let busy = $state(false);
  let titleEl = $state<HTMLInputElement>();
  let custom = $state<Set<number>>(new Set());

  const folders = $derived([...new Set(app.items.map((i) => i.folder).filter(Boolean))] as string[]);
  const isNew = editing.id === null;

  (async () => {
    try {
      d = editing.id ? await api.itemDraft(editing.id) : await api.itemNewDraft(editing.type);
      if (d && SITE_KINDS.includes(d.type) && d.sites.length === 0) d.sites = [''];
      setTimeout(() => titleEl?.focus(), 30);
    } catch (e) {
      toastError(e);
      app.editing = null;
    }
  })();

  const multiline = (label: string) => ['private key', 'public key', 'address'].includes(label.toLowerCase());
  const isPassword = (label: string) => ['password', 'passphrase', 'pwd', '비밀번호'].includes(label.toLowerCase());

  async function score(i: number) {
    if (!d) return;
    const v = d.fields[i]?.value ?? '';
    if (!isPassword(d.fields[i].label)) return;
    try {
      scores = { ...scores, [i]: (await api.strength(v)).strength };
    } catch {}
  }

  $effect(() => {
    if (!d) return;
    d.fields.forEach((f, i) => {
      void f.value;
      if (isPassword(f.label)) score(i);
    });
  });

  function addField() {
    if (!d) return;
    d.fields.push({ label: '', value: '', secret: false });
    custom = new Set([...custom, d.fields.length - 1]);
  }

  function addTag() {
    const v = tagText.trim().replace(/,$/, '');
    if (d && v && !d.tags.includes(v)) d.tags.push(v);
    tagText = '';
  }

  async function save() {
    if (!d || busy) return;
    errors = {};
    if (tagText.trim()) addTag();
    busy = true;
    try {
      const snapshot = $state.snapshot(d) as Draft;
      snapshot.sites = snapshot.sites.filter((s) => s.trim());
      const r = await api.itemSave(editing.id, snapshot);
      await refreshItems();
      app.selected = r.id;
      app.editing = null;
    } catch (e) {
      const f = failOf(e);
      if (f.code === 'title') errors.title = errorText(f);
      else if (f.code === 'totp') errors.totp = errorText(f);
      else errors.other = errorText(f);
    }
    busy = false;
  }

  function cancel() {
    app.editing = null;
    if (isNew && mode === 'compact') app.compactPane = 'list';
  }

  function keys(e: KeyboardEvent) {
    if (app.sheet || app.prompts.length) return;
    if (cmdKey(e) && e.key.toLowerCase() === 's') {
      e.preventDefault();
      save();
    } else if (e.key === 'Escape' && genFor === null) {
      e.preventDefault();
      cancel();
    }
  }

  const sensitive = $derived(d ? SENSITIVE.includes(d.type) : false);
  const defaultAccess = $derived(sensitive ? 'never' : (app.status?.agentDefault ?? 'unlocked'));
</script>

<svelte:window onkeydown={keys} />

<div class="bar drag">
  <button class="btn quiet" onclick={cancel}>{t('common.cancel')}</button>
  <span class="spacer"></span>
  <button class="btn primary" onclick={save} disabled={busy || !d} title={`${t('common.save')} (${mod}S)`}>{t('common.save')}</button>
</div>

<div class="scroll">
  {#if d}
    <form class="editor" onsubmit={(e) => (e.preventDefault(), save())}>
      <div class="hero">
        <ItemIcon type={d.type} title={d.title} size={48} />
        <div class="titlebox">
          <input
            bind:this={titleEl}
            class="title"
            class:invalid={!!errors.title}
            bind:value={d.title}
            placeholder={isNew ? t('edit.newTitle', { type: typeName(d.type) }) : t('edit.name')}
            aria-label={t('edit.name')}
          />
          <span class="faint">{typeName(d.type)}</span>
          {#if errors.title}<span class="error-text">{errors.title}</span>{/if}
        </div>
        <button type="button" class="btn quiet icon" class:fav={d.favorite} onclick={() => (d!.favorite = !d!.favorite)} aria-label={t('detail.favorite')}>
          <Icon name={d.favorite ? 'starFill' : 'star'} />
        </button>
      </div>

      <div class="card group">
        {#each d.fields as f, i (i)}
          <div class="frow">
            {#if custom.has(i) || !has(`field.${f.label.toLowerCase()}`)}
              <input class="flabel edit" bind:value={f.label} placeholder={t('edit.fieldLabel')} aria-label={t('edit.fieldLabel')} />
            {:else}
              <span class="flabel">{fieldLabel(f.label)}</span>
            {/if}
            <div class="fval">
              {#if multiline(f.label)}
                <textarea class="plain mono" rows="3" bind:value={f.value} spellcheck="false"></textarea>
              {:else}
                <input
                  class="plain"
                  class:mono={f.secret}
                  type={f.secret && !shown[i] ? 'password' : 'text'}
                  bind:value={f.value}
                  placeholder={fieldLabel(f.label || t('edit.fieldValue'))}
                  autocomplete="off"
                  autocapitalize="off"
                  spellcheck="false"
                />
              {/if}
              <span class="ftools">
                {#if isPassword(f.label) && f.value}<Strength score={scores[i] ?? 0} label={false} />{/if}
                {#if f.secret}
                  <button type="button" class="btn quiet icon" onclick={() => (shown = { ...shown, [i]: !shown[i] })} aria-label={shown[i] ? t('common.hide') : t('common.show')}>
                    <Icon name={shown[i] ? 'eyeOff' : 'eye'} />
                  </button>
                {/if}
                {#if isPassword(f.label)}
                  <button type="button" class="btn quiet icon" onclick={() => (genFor = genFor === i ? null : i)} title={t('edit.generate')} aria-label={t('edit.generate')}><Icon name="wand" /></button>
                {/if}
                <button type="button" class="btn quiet icon lock" class:on={f.secret} onclick={() => (f.secret = !f.secret)} title={t('edit.hidden')} aria-label={t('edit.hidden')}>
                  <Icon name={f.secret ? 'lock' : 'unlock'} />
                </button>
                <button type="button" class="btn quiet icon" onclick={() => d!.fields.splice(i, 1)} title={t('edit.removeField')} aria-label={t('edit.removeField')}><Icon name="x" /></button>
              </span>
            </div>
            {#if genFor === i}
              <div class="genpop">
                <GeneratorPanel
                  compact
                  onuse={(v) => {
                    f.value = v;
                    shown = { ...shown, [i]: true };
                    genFor = null;
                  }}
                />
              </div>
            {/if}
          </div>
        {/each}
        {#if d.totp !== null}
          <div class="frow">
            <span class="flabel">{t('detail.oneTime')}</span>
            <div class="fval">
              <input class="plain mono" bind:value={d.totp} placeholder={t('edit.oneTimePlaceholder')} autocomplete="off" spellcheck="false" />
              <span class="ftools"><button type="button" class="btn quiet icon" onclick={() => (d!.totp = null)} aria-label={t('edit.removeField')}><Icon name="x" /></button></span>
            </div>
            {#if errors.totp}<p class="error-text pad">{errors.totp}</p>{/if}
          </div>
        {/if}
        <div class="adds">
          <button type="button" class="btn quiet" onclick={addField}><Icon name="plus" />{t('edit.addField')}</button>
          {#if d.totp === null && (d.type === 'login' || d.type === 'api_credential')}
            <button type="button" class="btn quiet" onclick={() => (d!.totp = '')}><Icon name="clock" />{t('edit.addOneTime')}</button>
          {/if}
        </div>
      </div>

      <div class="card group">
        {#each d.sites as _, i (i)}
          <div class="frow">
            <span class="flabel">{i === 0 ? t('detail.websites') : ''}</span>
            <div class="fval">
              <input class="plain" bind:value={d.sites[i]} placeholder="https://example.com" autocomplete="off" autocapitalize="off" spellcheck="false" />
              <span class="ftools"><button type="button" class="btn quiet icon" onclick={() => d!.sites.splice(i, 1)} aria-label={t('edit.removeField')}><Icon name="x" /></button></span>
            </div>
          </div>
        {/each}
        <div class="adds"><button type="button" class="btn quiet" onclick={() => d!.sites.push('')}><Icon name="globe" />{t('edit.addWebsite')}</button></div>
      </div>

      <div>
        <label class="label" for="ed-notes">{t('detail.notes')}</label>
        <textarea id="ed-notes" class="input" rows="4" bind:value={d.notes} placeholder={t('edit.notesPlaceholder')}></textarea>
      </div>

      <div class="two">
        <div>
          <label class="label" for="ed-folder">{t('detail.folder')}</label>
          <input id="ed-folder" class="input" list="folders" value={d.folder ?? ''} oninput={(e) => (d!.folder = (e.target as HTMLInputElement).value || null)} placeholder={t('edit.folderPlaceholder')} />
          <datalist id="folders">{#each folders as f}<option value={f}></option>{/each}</datalist>
        </div>
        <div>
          <label class="label" for="ed-tags">{t('detail.tags')}</label>
          <div class="tagbox input">
            {#each d.tags as tg, i}
              <span class="chip">{tg}<button type="button" onclick={() => d!.tags.splice(i, 1)} aria-label={t('common.delete')}><Icon name="x" size={11} /></button></span>
            {/each}
            <input
              id="ed-tags"
              bind:value={tagText}
              placeholder={d.tags.length ? '' : t('edit.tagsPlaceholder')}
              onkeydown={(e) => {
                if (e.key === 'Enter' || e.key === ',') {
                  e.preventDefault();
                  addTag();
                } else if (e.key === 'Backspace' && !tagText && d!.tags.length) d!.tags.pop();
              }}
            />
          </div>
        </div>
      </div>

      <div class="block">
        <span class="label"><Icon name="bot" size={14} />{t('detail.agent')}</span>
        <Segmented
          size="sm"
          options={[
            { value: 'default', label: t('access.default', { v: t(`access.${defaultAccess}` as Key) }) },
            { value: 'always', label: t('access.always') },
            { value: 'unlocked', label: t('access.unlocked') },
            { value: 'never', label: t('access.never') },
          ]}
          value={d.access ?? 'default'}
          onchange={(v) => (d!.access = v === 'default' ? null : (v as Draft['access']))}
        />
        <p class="hint">{t(`access.${d.access ?? defaultAccess}Hint` as Key)}</p>
      </div>

      {#if errors.other}<p class="error-text">{errors.other}</p>{/if}
    </form>
  {/if}
</div>

<style>
  .bar {
    flex: none;
    height: var(--h-titlebar);
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: 0 var(--sp-3);
  }
  :global(.inset.compact) .bar {
    padding-left: 84px;
  }
  .bar :global(.btn) {
    -webkit-app-region: no-drag;
  }
  .spacer {
    flex: 1;
  }
  .scroll {
    flex: 1;
    overflow: auto;
    padding: 0 var(--sp-6) var(--sp-10);
  }
  .editor {
    max-width: 600px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: var(--sp-4);
    animation: rise var(--dur) var(--ease-out);
  }
  .hero {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: var(--sp-1) 0;
  }
  .titlebox {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .title {
    width: 100%;
    padding: 0;
    border: 0;
    outline: 0;
    background: transparent;
    font-size: var(--text-2xl);
    font-weight: var(--w-semibold);
    letter-spacing: var(--tracking-tight);
    color: var(--fg);
  }
  .title:focus-visible {
    outline: none;
  }
  .title::placeholder {
    color: var(--fg-3);
  }
  .title.invalid::placeholder {
    color: var(--danger);
  }
  .fav {
    color: var(--fg);
  }
  .group {
    overflow: visible;
  }
  .frow {
    position: relative;
    display: grid;
    grid-template-columns: 112px minmax(0, 1fr);
    align-items: center;
    column-gap: var(--sp-3);
    min-height: 38px;
    padding: 4px var(--sp-1) 4px var(--sp-3);
  }
  .frow > .genpop,
  .frow > .pad {
    grid-column: 1 / -1;
  }
  .frow + .frow::before,
  .adds::before {
    content: '';
    position: absolute;
    top: 0;
    left: var(--sp-3);
    right: 0;
    border-top: 1px solid var(--border);
  }
  .frow:focus-within {
    background: color-mix(in srgb, var(--accent) 9%, transparent);
  }
  .flabel {
    font-size: var(--text-md);
    color: var(--fg-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .flabel.edit {
    width: 100%;
    padding: 0;
    border: 0;
    outline: 0;
    background: transparent;
  }
  .fval {
    display: flex;
    align-items: center;
    gap: var(--sp-1);
  }
  .plain {
    flex: 1;
    min-width: 0;
    padding: 2px 0;
    border: 0;
    outline: 0;
    background: transparent;
    color: var(--fg);
    font-size: var(--text-md);
    resize: vertical;
  }
  .plain::placeholder {
    color: var(--fg-3);
    opacity: 0.6;
  }
  .ftools {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .ftools .btn {
    width: 24px;
    height: 24px;
    color: var(--fg-3);
  }
  .ftools .btn:hover {
    color: var(--fg);
  }
  .lock {
    color: var(--fg-3);
  }
  .lock.on {
    color: var(--accent-text);
  }
  .genpop {
    margin: var(--sp-2) 0 var(--sp-1) calc(-1 * var(--sp-2));
    padding: var(--sp-3);
    border-radius: var(--r-lg);
    background: var(--bg);
    box-shadow: 0 0 0 1px var(--border);
    animation: pop var(--dur) var(--ease-out);
  }
  .adds {
    display: flex;
    gap: var(--sp-1);
    position: relative;
    padding: var(--sp-1) var(--sp-1);
    flex-wrap: wrap;
  }
  .pad {
    padding-top: var(--sp-1);
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--sp-3);
  }
  @media (max-width: 640px) {
    .two {
      grid-template-columns: 1fr;
    }
    .scroll {
      padding: 0 var(--sp-4) var(--sp-8);
    }
  }
  .tagbox {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-1);
    height: auto;
    min-height: var(--size-control-lg);
    padding: var(--sp-1) var(--sp-2);
  }
  .tagbox input {
    flex: 1;
    min-width: 80px;
    border: 0;
    outline: 0;
    background: transparent;
  }
  .tagbox:focus-within {
    border-color: var(--accent-press);
    box-shadow: var(--focus-ring);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    height: 22px;
    padding: 0 var(--sp-1) 0 var(--sp-2);
    border-radius: var(--r-full);
    background: var(--bg-sunken);
    color: var(--fg);
    font-size: var(--text-xs);
  }
  .chip button {
    display: flex;
    padding: 2px;
    border: 0;
    background: transparent;
    color: inherit;
  }
  .block {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--sp-2);
  }
  .block .label {
    display: flex;
    align-items: center;
    gap: var(--sp-1);
    margin: 0;
  }
  .block .hint {
    margin: 0;
  }
</style>
