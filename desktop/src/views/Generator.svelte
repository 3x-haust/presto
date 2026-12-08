<script lang="ts">
  import GeneratorPanel from '../components/GeneratorPanel.svelte';
  import { t } from '../lib/i18n';
</script>

<div class="pagewrap">
  <header>
    <h1>{t('gen.title')}</h1>
  </header>
  <div class="body"><GeneratorPanel /></div>
</div>

<style>
  .pagewrap {
    flex: 1;
    overflow: auto;
    padding: var(--sp-6) var(--sp-6) var(--sp-10);
  }
  header,
  .body {
    max-width: 600px;
    margin: 0 auto;
  }
  header {
    margin-bottom: var(--sp-6);
  }
  h1 {
    font-size: var(--text-2xl);
    font-weight: var(--w-semibold);
    line-height: var(--lh-tight);
  }
</style>
