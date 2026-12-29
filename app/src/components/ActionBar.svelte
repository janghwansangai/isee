<script lang="ts">
  // 사진을 고르면 아래에 떠오르는 작업 막대: 우클릭 메뉴에 숨어 있던 자주 쓰는 일을 바로 보이게.
  // 동작은 메뉴·우클릭과 같은 명령(App의 onMenu)으로 한다. 나머지는 "더 보기"가 우클릭 메뉴를 연다.
  import { store } from "../lib/store.svelte";
  import { isMac } from "../lib/api";
  import Icon from "./Icon.svelte";

  let { onAction, onMore }: { onAction: (id: string) => void; onMore: () => void } = $props();

  const M = isMac ? "⌘" : "Ctrl+";
  let n = $derived(store.selected.size);
  let images = $derived.by(() => {
    let k = 0;
    for (const i of store.selected) if (store.entries[i]?.kind === "image") k++;
    return k;
  });

  type Act = { id: string; label: string; icon: string; tone: string; tip: string; run: () => void };
  let acts = $derived.by((): Act[] => {
    const out: Act[] = [];
    const a = (id: string, label: string, icon: string, tone: string, tip: string, run = () => onAction(id)) => out.push({ id, label, icon, tone, tip, run });
    // 빠른 고르기 중에 한 장만 골랐으면 남김(P) 표시한 사진끼리 비교
    const cmp = store.compareTargets();
    if (cmp.paths.length >= 2)
      a("compare", cmp.picked ? "남김 비교" : "비교", "compare", "pick", cmp.picked ? `남김 표시한 ${Math.min(cmp.paths.length, 9)}장을 크게 나란히 비교 (C)` : `고른 사진을 크게 나란히 비교 (C)`);
    if (images) {
      a("edit", "편집", "adjust", "make", "편집 (E)");
      a("ctx:turn:cw90", "돌리기", "rotate", "make", "시계 방향 90° (R · 반대로 Shift+R)");
      a("convert", "크기·형식", "resize", "make", "크기 · 형식 · 용량 · 화질 바꾸기", () => (store.convertOpen = true));
      a("ctx:share", "공유용", "share", "make", "공유용으로 저장: 2048px · JPG · 위치 정보 지우기");
      a("print", "인쇄", "print", "make", `인쇄 (${M}P)`);
    }
    a("ctx:move_to", "옮기기", "move", "org", "다른 폴더로 옮기기 (숫자 1~9: 빠른 이동)");
    a("ctx:clip_copy", "복사", "copy", "org", `복사 (${M}C) — 다른 폴더나 Finder·탐색기에서 붙여넣기`);
    a("more", "더 보기", "more", "view", "이름 바꾸기 · 빠른 이동 · 워터마크 등 (우클릭 메뉴)", onMore);
    a("trash", "휴지통", "trash", "danger", "휴지통으로 (Delete) · 되돌릴 수 있어요");
    return out;
  });
</script>

<div class="bar" role="toolbar" aria-label="고른 항목으로 할 일">
  <div class="count">
    <button class="clear" onclick={() => store.selected.clear()} aria-label="고르기 해제 (Esc)" title="고르기 해제 (Esc)">
      <Icon name="x" size={13} weight={2.4} />
    </button>
    <b>{n}{images === n ? "장" : "개"} 고름</b>
  </div>
  {#each acts as x (x.id)}
    <button class="act" style="--tone: var(--{x.tone === 'danger' ? 'no-text' : `c-${x.tone}`})" title={x.tip} onclick={x.run}>
      <Icon name={x.icon} size={20} weight={1.8} />
      <span>{x.label}</span>
    </button>
  {/each}
</div>

<style>
  .bar {
    position: absolute;
    left: 50%;
    bottom: 16px;
    transform: translateX(-50%);
    z-index: 20;
    display: flex;
    align-items: center;
    gap: 2px;
    max-width: calc(100% - 24px);
    padding: 5px;
    border-radius: 16px;
    background: var(--bar);
    border: 1px solid var(--border);
    box-shadow: 0 12px 36px var(--shadow);
  }
  .count {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 52px;
    padding: 0 12px 0 6px;
    margin-right: 4px;
    border-right: 1px solid var(--border);
    white-space: nowrap;
  }
  .clear {
    width: 26px;
    height: 26px;
    border-radius: 13px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--panel-2);
    color: var(--text-dim);
  }
  .clear:hover {
    color: var(--text);
    background: var(--hover);
  }
  .act {
    width: 62px;
    height: 52px;
    flex: none;
    border-radius: 10px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    color: var(--tone);
  }
  .act span {
    font-size: 11px;
    color: var(--text-dim);
    white-space: nowrap;
  }
  .act:hover {
    background: var(--hover);
  }
  .act:hover span {
    color: var(--text);
  }
  /* 좁은 창: 글자는 숨기고 아이콘만 */
  @media (max-width: 860px) {
    .act {
      width: 42px;
    }
    .act span {
      display: none;
    }
  }
</style>
