<script lang="ts">
  type Property = {
    name: String;
    description: String;
  }
  type HungData = {
    data: {
      items: {
        name: String;
        description: String;
        [key: string]: unknown;
      }[];
      // items: String;
      [key: string]: unknown;
    };
    [key: string]: unknown;
  };

  import { invoke } from "@tauri-apps/api/core";

  let name = $state("");
  let greetMsg = $state("");
  let loading = $state(false);
  
  let datum = $state<HungData>({ data: { items: [] } });

  async function greet(event: Event) {
    event.preventDefault();
    // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
    greetMsg = await invoke("greet", { name });
  }

  async function getData(event: Event) {
    event.preventDefault();
    loading = true;
    try {
      // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
      datum = await invoke("fetch_hung_data");
      greetMsg = "Found " + datum.data.items.length + " Properties";
      greetMsg += " in the Hung Data";
    } catch (e) {
      console.error(e);
      greetMsg = "Failed to fetch data";
    } finally {
      loading = false;
    }
  }
</script>

<main class="dashboard">
  <header class="app-header">
    <h1>Hung Data Dashboard</h1>

    <div class="row">
      <a href="https://vite.dev" target="_blank">
        <img src="/vite.svg" class="logo vite" alt="Vite Logo" />
      </a>
      <a href="https://tauri.app" target="_blank">
        <img src="/tauri.svg" class="logo tauri" alt="Tauri Logo" />
      </a>
      <a href="https://svelte.dev" target="_blank">
        <img src="/svelte.svg" class="logo svelte-kit" alt="SvelteKit Logo" />
      </a>
    </div>
  </header>

  <section class="controls">
    <form class="greet-form" onsubmit={greet}>
      <input id="greet-input" placeholder="Enter a name..." bind:value={name} />
      <button type="submit">Greet</button>
    </form>

    <div class="fetch-controls">
      <button type="button" onclick={getData} disabled={loading}>
        {loading ? 'Fetching...' : 'Fetch Data'}
      </button>
    </div>
  </section>

  <div class="status-message">
    <p>{greetMsg}</p>
  </div>

  {#if loading}
    <div class="loader">Loading data...</div>
  {:else if datum.data.items && Array.isArray(datum.data.items)}
    <div class="card-grid">
      {#each datum.data.items as item (item.name)}
        <div class="card">
          <h3>{item.name}</h3>
          <p>{item.description}</p>
        </div>
      {/each}
    </div>
  {/if}
</main>

<style>
  :root {
    font-family: Inter, Avenir, Helvetica, Arial, sans-serif;
    font-size: 16px;
    line-height: 24px;
    font-weight: 400;

    color: #0f0f0f;
    background-color: #f6f6f6;

    font-synthesis: none;
    text-rendering: optimizeLegibility;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
    -webkit-text-size-adjust: 100%;
  }

  .dashboard {
    max-width: 1200px;
    margin: 0 auto;
    padding: 2rem;
  }

  .app-header {
    margin-bottom: 2rem;
    text-align: center;
  }

  .logo {
    height: 3em;
    padding: 0.5em;
    will-change: filter;
    transition: 0.75s;
  }

  .logo:hover {
    filter: drop-shadow(0 0 2em rgba(0,0,0,0.2));
  }

  .logo.vite:hover { filter: drop-shadow(0 0 2em #747bff); }
  .logo.svelte-kit:hover { filter: drop-shadow(0 0 2em #ff3e00); }
  .logo.tauri:hover { filter: drop-shadow(0 0 2em #24c8db); }

  .row {
    display: flex;
    justify-content: center;
    margin-top: 1rem;
  }

  .controls {
    display: flex;
    gap: 1rem;
    justify-content: center;
    margin-bottom: 2rem;
    flex-wrap: wrap;
    align-items: center;
  }

  .greet-form {
    display: flex;
    gap: 0.5rem;
  }

  .status-message {
    text-align: center;
    margin-bottom: 2rem;
    font-weight: 500;
  }

  .card-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 1.5rem;
  }

  .card {
    background: white;
    padding: 1.5rem;
    border-radius: 12px;
    box-shadow: 0 4px 6px rgba(0,0,0,0.05);
    transition: transform 0.2s ease, box-shadow 0.2s ease;
    border: 1px solid rgba(0,0,0,0.05);
  }

  .card:hover {
    transform: translateY(-4px);
    box-shadow: 0 12px 20px rgba(0,0,0,0.1);
  }

  .card h3 {
    margin: 0 0 0.5rem 0;
    font-size: 1.25rem;
  }

  .card p {
    margin: 0;
    color: #555;
    font-size: 0.95rem;
  }

  .loader {
    text-align: center;
    padding: 3rem;
    font-size: 1.2rem;
    color: #666;
  }

  a {
    font-weight: 500;
    color: #646cff;
    text-decoration: inherit;
  }

  a:hover {
    color: #535bf2;
  }

  h1 {
    text-align: center;
    margin-bottom: 1rem;
  }

  input,
  button {
    border-radius: 8px;
    border: 1px solid transparent;
    padding: 0.6em 1.2em;
    font-size: 1em;
    font-weight: 500;
    font-family: inherit;
    color: #0f0f0f;
    background-color: #ffffff;
    transition: border-color 0.25s, background-color 0.25s;
    box-shadow: 0 2px 2px rgba(0, 0, 0, 0.1);
  }

  button {
    cursor: pointer;
    background-color: #f9f9f9;
  }

  button:hover {
    border-color: #396cd8;
    background-color: #fff;
  }

  button:active {
    border-color: #396cd8;
    background-color: #e8e8e8;
  }

  button:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }

  input:focus,
  button:focus {
    outline: none;
    border-color: #646cff;
  }

  @media (prefers-color-scheme: dark) {
    :root {
      color: #f6f6f6;
      background-color: #2f2f2f;
    }

    a:hover {
      color: #24c8db;
    }

    input,
    button {
      color: #ffffff;
      background-color: #0f0f0f98;
    }

    button:active {
      background-color: #0f0f0f69;
    }

    .card {
      background: #1a1a1a;
      border-color: rgba(255,255,255,0.05);
    }

    .card p {
      color: #aaa;
    }

    .loader {
      color: #aaa;
    }
  }
</style>
