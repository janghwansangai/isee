<script lang="ts">
  import { store } from "../lib/store.svelte";
  import { api, fmtDate, fmtSize, thumbUrl, type Info } from "../lib/api";
  import Icon from "./Icon.svelte";

  let info = $state.raw<Info | null>(null);
  const memo = new Map<string, Info>();
  let timer = 0;

  let entry = $derived(store.entries[store.focus]);
  let multi = $derived(store.selected.size > 1);
  /** 남김·버림·별점을 매길 수 있는지 (고른 것 가운데 사진이 있을 때) */
  let images = $derived.by(() => {
    let n = 0;
    for (const i of store.selected) if (store.entries[i]?.kind === "image") n++;
    return n;
  });
  /** 한 장이면 그 사진의 표시, 여러 장이면 모두 같을 때만 */
  let mark = $derived.by(() => {
    if (!multi) return entry?.kind === "image" ? store.markOf(entry.path) : { flag: 0, rating: 0 };
    let first: { flag: number; rating: number } | null = null;
    for (const i of store.selected) {
      const e = store.entries[i];
      if (e?.kind !== "image") continue;
      const m = store.markOf(e.path);
      if (!first) first = m;
      else if (first.flag !== m.flag || first.rating !== m.rating) return { flag: 0, rating: 0 };
    }
    return first ?? { flag: 0, rating: 0 };
  });
  function setFlag(f: number) {
    store.setMarks(store.imageTargets(), mark.flag === f ? 0 : f);
  }
  function setRating(r: number) {
    store.setMarks(store.imageTargets(), undefined, mark.rating === r ? 0 : r);
  }
  let totalSize = $derived.by(() => {
    let s = 0;
    for (const i of store.selected) s += store.entries[i]?.size ?? 0;
    return s;
  });

  // 포커스가 빠르게 바뀌는 동안(키를 누르고 있을 때)은 정보를 읽지 않는다
  $effect(() => {
    const e = entry;
    clearTimeout(timer);
    if (!e || e.kind === "dir") {
      info = null;
      return;
    }
    const key = `${e.path}|${e.mtime}`;
    const hit = memo.get(key);
    if (hit) {
      info = hit;
      return;
    }
    // 앞 파일의 정보가 남아 보이지 않게
    info = null;
    timer = window.setTimeout(async () => {
      try {
        const r = await api.fileInfo(e.path);
        memo.set(key, r);
        if (store.entries[store.focus]?.path === e.path) info = r;
      } catch {
        info = null;
      }
    }, 90);
  });
</script>

<aside class="panel" aria-label="정보">
  {#snippet marks()}
    <div class="marks">
      <button class="flag pick" class:on={mark.flag === 1} onclick={() => setFlag(1)} title="남김 (P) · 다시 누르면 지움">
        <Icon name="check" size={15} weight={2.4} />남김
      </button>
      <button class="flag reject" class:on={mark.flag === -1} onclick={() => setFlag(-1)} title="버림 (X) · 다시 누르면 지움">
        <Icon name="x" size={15} weight={2.4} />버림
      </button>
    </div>
    <div class="stars" role="group" aria-label="별점 (숫자 1~5)">
      {#each [1, 2, 3, 4, 5] as k (k)}
        <button class="star" class:on={k <= mark.rating} onclick={() => setRating(k)} aria-label="별점 {k}" title="별점 {k}{k === mark.rating ? ' · 다시 누르면 지움' : ''}">
          <Icon name="star" size={20} fill={k <= mark.rating} />
        </button>
      {/each}
    </div>
  {/snippet}
  {#if multi}
    <div class="title">{store.selected.size}개 선택</div>
    {#if images}{@render marks()}{/if}
    <dl>
      <dt>총 크기</dt>
      <dd>{fmtSize(totalSize)}</dd>
    </dl>
  {:else if entry}
    {#if entry.kind === "image" || entry.kind === "video" || entry.kind === "pdf"}
      <div class="preview">
        <img src={thumbUrl(entry, store.focus)} alt="" draggable="false" onerror={(e) => ((e.currentTarget as HTMLElement).style.visibility = "hidden")} onload={(e) => ((e.currentTarget as HTMLElement).style.visibility = "")} />
      </div>
    {/if}
    <div class="title" title={entry.name}>{entry.name}</div>
    {#if entry.kind === "image"}{@render marks()}{/if}
    <dl>
      {#if entry.kind !== "dir"}
        <dt>크기</dt>
        <dd>{fmtSize(entry.size)}</dd>
      {/if}
      {#if info?.width}
        <dt>해상도</dt>
        <dd>{info.width} × {info.height} ({((info.width * (info.height ?? 0)) / 1e6).toFixed(1)}MP)</dd>
      {/if}
      {#if info?.format}
        <dt>형식</dt>
        <dd>{info.format}</dd>
      {/if}
      {#if info?.taken}
        <dt>촬영</dt>
        <dd>{info.taken.replace(/^(\d{4}):(\d{2}):(\d{2})/, "$1-$2-$3")}</dd>
      {/if}
      <dt>수정</dt>
      <dd>{fmtDate(entry.mtime)}</dd>
      {#if info?.camera}
        <dt>카메라</dt>
        <dd>{info.camera}</dd>
      {/if}
      {#if info?.lens}
        <dt>렌즈</dt>
        <dd>{info.lens}</dd>
      {/if}
      {#if info?.exposure || info?.fnumber || info?.iso}
        <dt>노출</dt>
        <dd>
          {[info.exposure, info.fnumber, info.iso ? `ISO ${info.iso}` : null, info.focal]
            .filter(Boolean)
            .join("  ")}
        </dd>
      {/if}
      {#if entry.cloud || info?.cloud}
        <dt>위치</dt>
        <dd>☁ 클라우드에만 있음 (열면 내려받음)</dd>
      {/if}
      {#if Number.isFinite(info?.gps?.[0]) && Number.isFinite(info?.gps?.[1])}
        <dt>위치</dt>
        <!-- 사진을 넘기는 순간 info가 먼저 비워질 수 있어 ?.로 읽는다 (값이 없으면 빈칸) -->
        <dd>{info?.gps?.[0]?.toFixed(5) ?? ""}, {info?.gps?.[1]?.toFixed(5) ?? ""}</dd>
      {/if}
    </dl>
  {:else}
    <div class="none">선택한 항목 없음</div>
  {/if}
</aside>

<style>
  .panel {
    height: 100%;
    overflow-y: auto;
    padding: 12px;
    background: var(--panel);
    border-left: 1px solid var(--border);
    user-select: text;
    -webkit-user-select: text;
  }
  .preview {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 180px;
    margin-bottom: 10px;
    border-radius: var(--radius);
    background: var(--thumb-bg);
    overflow: hidden;
  }
  .preview img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
  }
  .title {
    font-weight: 600;
    word-break: break-all;
    margin-bottom: 10px;
  }
  dl {
    display: grid;
    grid-template-columns: 52px 1fr;
    gap: 6px 8px;
    margin: 0;
    font-size: 12px;
  }
  dt {
    color: var(--text-faint);
  }
  dd {
    margin: 0;
    color: var(--text-dim);
    word-break: break-all;
    font-variant-numeric: tabular-nums;
  }
  .marks {
    display: flex;
    gap: 6px;
    margin-bottom: 8px;
  }
  .flag {
    flex: 1;
    height: 32px;
    border-radius: 8px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    font-weight: 600;
    border: 1px solid var(--border);
    color: var(--text-dim);
  }
  .flag:hover {
    background: var(--hover);
  }
  .flag.pick.on {
    color: var(--ok-text);
    border-color: var(--ok);
    background: color-mix(in srgb, var(--ok) 16%, transparent);
  }
  .flag.reject.on {
    color: var(--no-text);
    border-color: var(--danger);
    background: color-mix(in srgb, var(--danger) 14%, transparent);
  }
  .stars {
    display: flex;
    gap: 2px;
    margin-bottom: 12px;
  }
  .star {
    width: 30px;
    height: 30px;
    border-radius: 6px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--text-faint);
  }
  .star.on {
    color: var(--star);
  }
  .star:hover {
    background: var(--hover);
  }
  .none {
    color: var(--text-faint);
    text-align: center;
    margin-top: 40px;
  }
</style>
