<script lang="ts">
  // 크기·형식·용량·화질 바꾸기 (도구 막대 "만들기·보내기"와 고르면 뜨는 작업 막대에서 연다).
  // 고르는 대로 바로 실행하고 닫는다. 실제 변환은 우클릭 메뉴와 같은 명령("ctx:resize:…")으로.
  import { onMount } from "svelte";
  import { store } from "../lib/store.svelte";
  import { api, isMac, type OutFormat } from "../lib/api";
  import Icon from "./Icon.svelte";

  let { onAction }: { onAction: (id: string) => void } = $props();

  const LABEL: Record<OutFormat, string> = { jpeg: "JPG", png: "PNG", webp: "WebP", heic: "HEIC", avif: "AVIF", tiff: "TIFF", bmp: "BMP" };
  let formats = $state<OutFormat[]>(["jpeg", "png", "webp"]);
  onMount(() => {
    api.convertFormats().then((f) => (formats = f)).catch(() => undefined);
  });

  let count = $derived(store.imageTargets().length);
  const sections: { title: string; icon: string; items: [string, string][] }[] = [
    {
      title: "크기",
      icon: "resize",
      items: [
        ["ctx:resize:pct:50", "50%"],
        ["ctx:resize:pct:25", "25%"],
        ["ctx:resize:long:3840", "긴 변 3840 (4K)"],
        ["ctx:resize:long:2560", "2560"],
        ["ctx:resize:long:1920", "1920 (FHD)"],
        ["ctx:resize:long:1280", "1280"],
        ["ctx:resize:long:800", "800"],
        ["ctx:resize:custom", "직접 입력…"],
      ],
    },
    {
      title: "용량",
      icon: "compress",
      items: [
        ["ctx:size:300000", "300KB 이하"],
        ["ctx:size:500000", "500KB 이하"],
        ["ctx:size:1000000", "1MB 이하"],
        ["ctx:size:2000000", "2MB 이하"],
        ["ctx:size:5000000", "5MB 이하"],
        ["ctx:size:custom", "직접 입력…"],
      ],
    },
    {
      title: "화질",
      icon: "adjust",
      items: [
        ["ctx:quality:95", "95 (최고)"],
        ["ctx:quality:90", "90"],
        ["ctx:quality:80", "80"],
        ["ctx:quality:70", "70"],
        ["ctx:quality:60", "60 (작게)"],
        ["ctx:quality:custom", "직접 입력…"],
      ],
    },
  ];

  function run(id: string) {
    store.convertOpen = false;
    onAction(id);
  }
  function close() {
    store.convertOpen = false;
  }
  let save = $derived(store.settings.convert_save);
  let folderName = $derived(store.settings.convert_folder?.split(/[\\/]/).filter(Boolean).pop() ?? "");
</script>

<div class="backdrop" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && close()}>
  <div class="panel" role="dialog" aria-label="크기·형식·용량 바꾸기">
    <div class="head">
      <span class="chip"><Icon name="resize" size={20} weight={1.8} /></span>
      <div class="htext">
        <b>크기·형식·용량 바꾸기</b>
        <span>고른 사진 {count}장 · 누르면 바로 바꿉니다 (되돌리기 {isMac ? "⌘Z" : "Ctrl+Z"})</span>
      </div>
      <button class="icon-btn" onclick={close} aria-label="닫기 (Esc)" title="닫기 (Esc)"><Icon name="close" size={16} /></button>
    </div>

    <section>
      <div class="stitle"><Icon name="convert" size={15} weight={1.8} />형식</div>
      <div class="opts">
        {#each formats as f (f)}
          <button class="opt" onclick={() => run(`ctx:format:${f}`)}>{LABEL[f]}로</button>
        {/each}
      </div>
    </section>
    {#each sections as s (s.title)}
      <section>
        <div class="stitle"><Icon name={s.icon} size={15} weight={1.8} />{s.title}</div>
        <div class="opts">
          {#each s.items as [id, label] (id)}
            <button class="opt" onclick={() => run(id)}>{label}</button>
          {/each}
        </div>
      </section>
    {/each}

    <section class="save">
      <div class="stitle"><Icon name="newfolder" size={15} weight={1.8} />저장 방식</div>
      <div class="opts">
        <button class="opt" class:on={save === "new"} onclick={() => store.setSettings({ convert_save: "new" })}>새 파일로 (원본 그대로)</button>
        <button class="opt" class:on={save === "overwrite"} onclick={() => store.setSettings({ convert_save: "overwrite" })}>원본에 덮어쓰기 (되돌리기 가능)</button>
        <button class="opt" class:on={save === "folder"} onclick={() => onAction("ctx:save:folder")}>
          {save === "folder" && folderName ? `폴더에: ${folderName}` : "정한 폴더에…"}
        </button>
      </div>
    </section>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 60;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--overlay);
  }
  .panel {
    width: min(560px, calc(100vw - 32px));
    max-height: calc(100vh - 60px);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 18px 20px 20px;
    border-radius: 14px;
    background: var(--panel);
    border: 1px solid var(--border);
    box-shadow: 0 20px 60px var(--shadow);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .chip {
    width: 40px;
    height: 40px;
    flex: none;
    border-radius: 11px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--c-make);
    background: var(--c-make-soft);
  }
  .htext {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .htext b {
    font-size: 15px;
  }
  .htext span {
    font-size: 12px;
    color: var(--text-dim);
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .stitle {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    font-weight: 600;
    color: var(--c-make);
  }
  .opts {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .opt {
    height: 32px;
    padding: 0 12px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--panel-2);
    font-size: 13px;
  }
  .opt:hover {
    border-color: var(--c-make);
    background: var(--c-make-soft);
  }
  .opt.on {
    border-color: var(--c-make);
    background: var(--c-make-soft);
    font-weight: 600;
  }
  .save {
    padding-top: 12px;
    border-top: 1px solid var(--border);
  }
</style>
