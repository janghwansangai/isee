<script lang="ts" module>
  /** 도구 막대 묶음 메뉴의 한 줄 */
  export type MenuItem =
    | { kind?: "action"; icon: string; title: string; desc?: string; key?: string; act: () => void; disabled?: boolean; checked?: boolean }
    | { kind: "chips"; title: string; options: { label: string; on: boolean; act: () => void; title?: string }[] }
    | { kind: "range"; title: string; value: number; min: number; max: number; step: number; input: (v: number) => void; change: (v: number) => void }
    | { kind: "sep" };
  /** 묶음: tone이 색 (고르기 노랑 · 정리 청록 · 만들기 보라 · 보기 파랑) */
  export type MenuGroup = {
    id: string;
    label: string;
    icon: string;
    tone: "pick" | "org" | "make" | "view";
    desc: string;
    tip: string;
    badge?: string;
    items: MenuItem[];
  };
</script>

<script lang="ts">
  import { store } from "../lib/store.svelte";
  import Icon from "./Icon.svelte";

  let { group, align = "right" }: { group: MenuGroup; align?: "left" | "right" } = $props();
  let root = $state<HTMLElement>();
  let open = $derived(store.toolMenu === group.id);

  function toggle() {
    store.toolMenu = open ? null : group.id;
  }
  function run(fn: () => void) {
    store.toolMenu = null;
    fn();
  }
  // 메뉴 밖을 누르면 닫는다
  function onDown(e: PointerEvent) {
    if (open && root && !root.contains(e.target as Node)) store.toolMenu = null;
  }
</script>

<svelte:window onpointerdown={onDown} />

<div class="wrap" bind:this={root} style="--tone: var(--c-{group.tone}); --tone-soft: var(--c-{group.tone}-soft)">
  <button class="group" class:open onclick={toggle} aria-haspopup="menu" aria-expanded={open} title={group.tip}>
    <span class="chip"><Icon name={group.icon} size={17} weight={1.8} /></span>
    <span class="label">{group.label}</span>
    {#if group.badge}<span class="badge">{group.badge}</span>{/if}
    <span class="caret"><Icon name="down" size={12} weight={2} /></span>
  </button>
  {#if open}
    <div class="menu" class:left={align === "left"} role="menu" aria-label={group.label}>
      <!-- 제목 줄: 누르는 항목과 헷갈리지 않게 아이콘에 상자를 두르지 않고, 아래에 줄을 긋는다 -->
      <div class="head">
        <span class="hic"><Icon name={group.icon} size={16} weight={2} /></span>
        <div class="htext"><b>{group.label}</b><span>{group.desc}</span></div>
      </div>
      {#each group.items as it, i (i)}
        {#if it.kind === "sep"}
          <div class="sep"></div>
        {:else if it.kind === "chips"}
          <div class="row">
            <span class="rtitle">{it.title}</span>
            <div class="chips">
              {#each it.options as o (o.label)}
                <button class="opt" class:on={o.on} title={o.title} onclick={o.act}>{o.label}</button>
              {/each}
            </div>
          </div>
        {:else if it.kind === "range"}
          {@const r = it}
          <div class="row">
            <span class="rtitle">{r.title}</span>
            <input
              type="range"
              min={r.min}
              max={r.max}
              step={r.step}
              value={r.value}
              oninput={(e) => r.input(Number(e.currentTarget.value))}
              onchange={(e) => r.change(Number(e.currentTarget.value))}
            />
          </div>
        {:else}
          {@const a = it}
          <button class="item" role="menuitem" disabled={a.disabled} onclick={() => run(a.act)}>
            <span class="ic"><Icon name={a.icon} size={18} weight={1.8} /></span>
            <span class="txt">
              <span class="t">{a.title}{#if a.checked}<span class="on">켜짐</span>{/if}</span>
              {#if a.desc}<span class="d">{a.desc}</span>{/if}
            </span>
            {#if a.key}<span class="key">{a.key}</span>{/if}
          </button>
        {/if}
      {/each}
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
  }
  .group {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 36px;
    padding: 0 8px 0 4px;
    border-radius: 9px;
    white-space: nowrap;
  }
  .group:hover,
  .group.open {
    background: var(--hover);
  }
  .chip {
    width: 28px;
    height: 28px;
    flex: none;
    border-radius: 8px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--tone);
    background: var(--tone-soft);
  }
  .label {
    font-weight: 600;
  }
  .badge {
    padding: 1px 6px;
    border-radius: 6px;
    font-size: 11px;
    font-weight: 700;
    color: var(--tone);
    background: var(--tone-soft);
  }
  .caret {
    display: flex;
    color: var(--text-faint);
  }
  .menu {
    position: absolute;
    top: 42px;
    right: 0;
    z-index: 30;
    width: 344px;
    max-height: calc(100vh - 70px);
    overflow-y: auto;
    padding: 8px;
    border-radius: 14px;
    background: var(--panel);
    border: 1px solid var(--border);
    box-shadow: 0 16px 40px var(--shadow);
  }
  .menu.left {
    left: 0;
    right: auto;
  }
  .head {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    margin: 0 4px 6px;
    padding: 4px 4px 10px;
    border-bottom: 1px solid var(--border);
    cursor: default;
  }
  .hic {
    display: flex;
    padding-top: 1px;
    color: var(--tone);
  }
  .htext {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .htext b {
    font-size: 13px;
    color: var(--tone);
  }
  .htext span {
    font-size: 12px;
    color: var(--text-dim);
  }
  .item {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 7px 8px;
    border-radius: 8px;
    text-align: left;
  }
  .item:hover:not(:disabled) {
    background: var(--hover);
  }
  .item:disabled {
    opacity: 0.45;
  }
  .ic {
    width: 32px;
    height: 32px;
    flex: none;
    border-radius: 8px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--tone);
    background: var(--tone-soft);
  }
  .txt {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .t {
    font-weight: 600;
  }
  .t .on {
    margin-left: 6px;
    padding: 0 5px;
    border-radius: 4px;
    font-size: 11px;
    color: var(--tone);
    background: var(--tone-soft);
  }
  .d {
    font-size: 12px;
    color: var(--text-dim);
    /* 한글이 낱자 단위로 끊기지 않게 ("다 음 사진" 대신 "다음 사진") */
    word-break: keep-all;
  }
  .key {
    font-size: 11px;
    color: var(--text-faint);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .sep {
    height: 1px;
    margin: 6px 8px;
    background: var(--border);
  }
  .row {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 6px 8px 8px;
  }
  .rtitle {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-dim);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .opt {
    height: 28px;
    padding: 0 10px;
    border-radius: 7px;
    font-size: 12px;
    border: 1px solid var(--border);
    color: var(--text-dim);
  }
  .opt:hover {
    background: var(--hover);
    color: var(--text);
  }
  .opt.on {
    border-color: var(--tone);
    background: var(--tone-soft);
    color: var(--text);
    font-weight: 600;
  }
  input[type="range"] {
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    accent-color: var(--tone);
  }
</style>
