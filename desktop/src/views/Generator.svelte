<script lang="ts">
  import GeneratorPanel from '../components/GeneratorPanel.svelte';
  import { t } from '../lib/i18n';
</script>

<div class="pagewrap">
  <header>
    <h1>{t('gen.title')}</h1>
    <p class="muted">{t('gen.body')}</p>
  </header>
  <div class="card body"><GeneratorPanel /></div>
</div>

<style>
  .pagewrap {
    flex: 1;
    overflow: auto;
    padding: var(--h-titlebar) var(--sp-6) var(--sp-10);
  }
  :global(.page .pagebar) + .pagewrap {
    padding-top: 0;
  }
  header,
  .body {
    max-width: 560px;
    margin: 0 auto;
  }
  header {
    margin-bottom: var(--sp-5);
  }
  h1 {
    font-size: var(--text-2xl);
    font-weight: var(--w-bold);
    letter-spacing: var(--tracking-tight);
  }
  .body {
    padding: var(--sp-5);
    animation: rise var(--dur-slow) var(--ease-out);
  }
</style>
