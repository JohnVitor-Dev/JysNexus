<script lang="ts">
  import { onMount } from 'svelte';
  import { Boxes, PanelLeft } from 'lucide-svelte';
  import { api, errorMessage } from './lib/api';

  let backend = $state<'checking' | 'ready' | 'offline'>('checking');
  let backendMessage = $state('');

  onMount(async () => {
    try {
      await api.ping();
      backend = 'ready';
    } catch (error) {
      backend = 'offline';
      backendMessage = errorMessage(error);
    }
  });
</script>

<div class="shell">
  <aside class="sidebar" aria-label="Navegação principal">
    <div class="brand">
      <span class="brand-mark" aria-hidden="true"><Boxes size={20} /></span>
      <span class="brand-name">JysNexus</span>
    </div>
    <nav>
      <button class="nav-item active" type="button" aria-current="page">
        <PanelLeft size={16} aria-hidden="true" />
        Ferramentas
      </button>
    </nav>
    <p class="sidebar-foot">Esqueleto — Fase 2</p>
  </aside>

  <main class="content">
    <header class="topbar">
      <div>
        <p class="eyebrow">Sistema modular</p>
        <h1>JysNexus</h1>
      </div>
    </header>
    <section class="placeholder">
      <h2>Base pronta para receber as ferramentas</h2>
      <p>
        O esqueleto do aplicativo foi criado. A interface completa, o catálogo e a execução
        controlada serão implementados pelas tarefas da Fase 3.
      </p>
      <p class="status" data-state={backend}>
        <span class="dot" aria-hidden="true"></span>
        {#if backend === 'checking'}
          Verificando a ponte Tauri…
        {:else if backend === 'ready'}
          Ponte Tauri respondendo.
        {:else}
          Fora do Tauri (preview web): {backendMessage}
        {/if}
      </p>
    </section>
  </main>
</div>

<style>
  .shell {
    display: flex;
    height: 100vh;
    background:
      radial-gradient(1100px 500px at 78% -10%, rgba(139, 92, 246, 0.12), transparent 60%),
      var(--color-bg);
  }

  .sidebar {
    width: var(--sidebar-width);
    flex: 0 0 auto;
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding: 18px 14px;
    background: var(--color-bg-elevated);
    border-right: 1px solid var(--color-border);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 4px 6px;
  }

  .brand-mark {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: var(--radius-md);
    color: #fff;
    background: linear-gradient(135deg, var(--color-accent-hover), var(--color-accent-strong));
    box-shadow: 0 8px 22px rgba(124, 58, 237, 0.35);
  }

  .brand-name {
    font-weight: 700;
    font-size: 16px;
    letter-spacing: -0.01em;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 9px 12px;
    border: 1px solid transparent;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--color-text-muted);
    font-weight: 500;
    text-align: left;
  }

  .nav-item.active {
    background: var(--color-accent-soft);
    border-color: rgba(139, 92, 246, 0.28);
    color: var(--color-text);
  }

  .sidebar-foot {
    margin-top: auto;
    padding: 0 8px;
    font-size: 11px;
    color: var(--color-text-faint);
  }

  .content {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .topbar {
    height: var(--topbar-height);
    display: flex;
    align-items: center;
    padding: 0 28px;
    border-bottom: 1px solid var(--color-border);
    background: rgba(15, 17, 23, 0.7);
    backdrop-filter: blur(8px);
  }

  .eyebrow {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.12em;
    color: var(--color-text-faint);
    font-weight: 600;
  }

  h1 {
    font-size: 19px;
    line-height: 1.2;
    letter-spacing: -0.01em;
  }

  .placeholder {
    max-width: 660px;
    margin: 72px auto 0;
    padding: 32px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-lg);
    background: linear-gradient(180deg, var(--color-surface), var(--color-bg-elevated));
    box-shadow: var(--shadow-md);
  }

  .placeholder h2 {
    font-size: 22px;
    letter-spacing: -0.02em;
    margin-bottom: 10px;
  }

  .placeholder p {
    color: var(--color-text-muted);
  }

  .status {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin-top: 22px;
    padding: 7px 12px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-full);
    background: var(--color-surface-2);
    color: var(--color-text-muted);
    font-size: 12px;
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--color-warning);
  }

  .status[data-state='ready'] .dot {
    background: var(--color-success);
  }

  .status[data-state='offline'] .dot {
    background: var(--color-text-faint);
  }
</style>
