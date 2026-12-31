<script lang="ts">
  import { store } from "../lib/store.svelte";
  import { isMac, type Settings } from "../lib/api";
  import Icon from "./Icon.svelte";
  import ToolMenu, { type MenuGroup, type MenuItem } from "./ToolMenu.svelte";

  /** 메뉴 막대·우클릭과 같은 동작 (App의 onMenu: "similar", "ctx:share" 등) */
  let { onAction }: { onAction: (id: string) => void } = $props();

  const M = isMac ? "⌘" : "Ctrl+";
  const S = isMac ? "⇧" : "Shift+";

  /** 경로를 클릭할 수 있는 조각으로: [{name, path}] */
  let crumbs = $derived.by(() => {
    const p = store.path;
    if (!p) return [];
    const win = /^[A-Za-z]:\\/.test(p);
    const sep = win ? "\\" : "/";
    const parts = p.split(sep).filter(Boolean);
    const out: { name: string; path: string }[] = [];
    let acc = "";
    parts.forEach((part, i) => {
      acc = win ? (i === 0 ? part + "\\" : acc.replace(/\\?$/, "\\") + part) : acc + "/" + part;
      out.push({ name: part, path: acc });
    });
    if (!win) out.unshift({ name: "/", path: "/" });
    // 너무 길면 앞부분을 줄인다
    return out.length > 5 ? [out[0], { name: "…", path: "" }, ...out.slice(-3)] : out;
  });

  let scopeText = $derived.by(() => {
    const parts: string[] = [];
    if (store.settings.include_subfolders) parts.push("하위 폴더 포함");
    if (store.extra.length) parts.push(`+${store.extra.length}곳`);
    return parts.length ? parts.join(" · ") : "이 폴더만";
  });

  /** 고른 것 가운데 사진 수 */
  let selImages = $derived.by(() => {
    let n = 0;
    for (const i of store.selected) if (store.entries[i]?.kind === "image") n++;
    return n;
  });
  let counts = $derived(store.cullCounts());
  /** U로 지울 사진: 고른(또는 보고 있는) 사진 가운데 남김·버림 표시가 있는 것 */
  let flagged = $derived(store.imageTargets().filter((p) => store.marks[p]?.flag).length);
  /** 비교할 사진: 고른 사진, 빠른 고르기 중이면 남김 표시한 사진 */
  let cmp = $derived(store.compareTargets());

  const set = (patch: Partial<Settings>) => store.setSettings(patch);
  const act = (id: string) => () => onAction(id);

  let groups = $derived.by((): MenuGroup[] => {
    const s = store.settings;
    const noImg = selImages === 0;
    const imgHint = noImg ? "사진을 먼저 고르세요" : undefined;
    const pickItems: MenuItem[] = [
      {
        icon: "flag",
        title: s.culling ? "빠른 고르기 끄기" : "빠른 고르기 켜기",
        desc: "P 남김 · X 버림 · U 지우기 · 1~5 별점, 누르면 바로 다음 사진",
        checked: s.culling,
        act: () => set({ culling: !s.culling }),
      },
      {
        icon: "unflag",
        title: "남김·버림 지우기",
        desc: flagged
          ? `${flagged.toLocaleString()}장을 다시 미정으로 · 별점은 그대로 (0 키로 지움)`
          : "남김·버림 표시한 사진을 고른 뒤 누르세요",
        key: "U",
        disabled: !flagged,
        act: act("ctx:flag:0"),
      },
      {
        icon: "compare",
        title: "나란히 비교",
        desc:
          cmp.paths.length >= 2
            ? `${cmp.picked ? "남김" : "고른"} ${Math.min(cmp.paths.length, 9)}장을 크게 맞대어 보기`
            : s.culling
              ? "P로 남김 표시하거나 사진을 2~9장 고른 뒤 누르세요"
              : "사진을 2~9장 고른 뒤 누르세요",
        key: "C",
        disabled: cmp.paths.length < 2,
        act: act("compare"),
      },
    ];
    if (s.culling) {
      pickItems.push({
        kind: "chips",
        title: "걸러 보기",
        options: (
          [
            ["all", "전체"],
            ["picked", `남김 ${counts.picked}`],
            ["unflagged", `미정 ${counts.unflagged}`],
            ["rejected", `버림 ${counts.rejected}`],
            ["rated", "별점 있는 것"],
          ] as const
        ).map(([v, label]) => ({ label, on: s.cull_filter === v, act: () => set({ cull_filter: v }) })),
      });
    }
    pickItems.push({
      icon: "trash",
      title: counts.rejected ? `버린 사진 ${counts.rejected}장 휴지통으로` : "버린 사진 휴지통으로",
      desc: counts.rejected ? "휴지통에서 언제든 되돌릴 수 있어요" : "X로 버림 표시한 사진이 없습니다",
      disabled: !counts.rejected,
      act: act("trash_rejected"),
    });

    return [
      {
        id: "pick",
        label: "고르기",
        icon: "flag",
        tone: "pick",
        tip: "좋은 사진만 남기기: 빠른 고르기 · 비교 · 버린 사진 정리",
        desc: "좋은 사진만 남기고 나머지는 한 번에 치우기",
        badge: s.culling ? "켜짐" : undefined,
        items: pickItems,
      },
      {
        id: "org",
        label: "정리",
        icon: "layers",
        tone: "org",
        tip: "자동으로 묶어 보기 · 폴더로 나누기",
        desc: "자동으로 묶어 보고, 폴더로 나누기",
        items: [
          { icon: "similar", title: "비슷한 사진", desc: "연속으로 찍은 사진에서 가장 잘 나온 한 장 추천", key: `${M}${S}S`, act: act("similar") },
          { icon: "person", title: "인물", desc: "얼굴로 학생별 모아 보기 · 인물별 폴더로 복사", key: `${M}${S}P`, act: act("people") },
          { icon: "calendar", title: "날짜·장소별 정리", desc: "찍은 날·달(월별)·장소로 폴더를 만들어 옮기기", key: `${M}${S}D`, act: act("organize") },
          {
            icon: "rename",
            title: "이름 한꺼번에 바꾸기",
            desc: store.selected.size > 1 ? `고른 ${store.selected.size}개 이름을 날짜·번호로` : "파일을 여러 개 고른 뒤 누르세요",
            disabled: store.selected.size < 2,
            act: act("ctx:batch_rename"),
          },
          { kind: "sep" },
          { icon: "quick", title: "빠른 이동 폴더 정하기", desc: "숫자 1~9 한 번으로 정해 둔 폴더로 보내기", key: "1~9", act: act("quick_folders") },
          { icon: "newfolder", title: "새 폴더", desc: "지금 폴더 안에 만들기", key: `${M}${S}N`, act: act("new_folder") },
          { icon: "clock", title: "분석 미리 해 두기", desc: "비슷한 사진·인물 분석을 뒤에서 미리 (사진 보기는 그대로 빠름)", act: act("analyze_ahead") },
        ],
      },
      {
        id: "make",
        label: "만들기·보내기",
        icon: "make",
        tone: "make",
        tip: "편집 · 돌리기 · 크기·형식 바꾸기 · 공유 · 인쇄",
        desc: "고치고, 크기·형식을 바꾸고, 내보내기",
        items: [
          { icon: "adjust", title: "편집", desc: imgHint ?? "자르기 · 밝기 · 글자 · 모자이크", key: "E", disabled: noImg, act: act("edit") },
          { icon: "rotate", title: "돌리기", desc: imgHint ?? `시계 방향 90° (${S}R은 반대로) · 화질 그대로`, key: "R", disabled: noImg, act: act("ctx:turn:cw90") },
          {
            icon: "resize",
            title: "크기·형식·용량 바꾸기…",
            desc: imgHint ?? "긴 변 1920px · JPG로 · 1MB 이하 · 화질",
            disabled: noImg,
            act: () => (store.convertOpen = true),
          },
          { icon: "share", title: "공유용으로 저장", desc: imgHint ?? "2048px · JPG · 위치 정보 지우기 (원본 그대로)", disabled: noImg, act: act("ctx:share") },
          { icon: "drop", title: "워터마크 넣기…", desc: imgHint ?? "학교 이름·날짜 글자 넣기", disabled: noImg, act: act("ctx:watermark") },
          { icon: "print", title: "인쇄…", desc: imgHint ?? "용지에 맞춤 · 모아 찍기 · 크게 나눠", key: `${M}P`, disabled: noImg, act: act("print") },
        ],
      },
      {
        id: "view",
        label: "보기",
        icon: "eye",
        tone: "view",
        tip: "보기 방식 · 크기 · 정렬 · 파일 종류 · 범위",
        desc: "어떻게 볼지 정하기",
        items: [
          {
            kind: "chips",
            title: "보기 방식",
            options: [
              { label: "썸네일", title: `${M}1`, on: s.view_mode !== "list", act: () => set({ view_mode: "grid" }) },
              { label: "목록", title: `${M}2 · 이름 · 날짜 · 크기 칸`, on: s.view_mode === "list", act: () => set({ view_mode: "list" }) },
            ],
          },
          ...(s.view_mode !== "list"
            ? ([
                {
                  kind: "range",
                  title: `썸네일 크기 (${M}+ ${M}-)`,
                  value: s.thumb_size,
                  min: 88,
                  max: 320,
                  step: 8,
                  input: (v: number) => (store.settings.thumb_size = v),
                  change: (v: number) => set({ thumb_size: v }),
                },
              ] as MenuItem[])
            : []),
          {
            kind: "chips",
            title: "정렬",
            options: [
              ...(
                [
                  ["name", "이름"],
                  ["date", "날짜"],
                  ["size", "크기"],
                  ["type", "종류"],
                  ["rating", "별점"],
                ] as const
              ).map(([v, label]) => ({ label, on: s.sort_by === v, act: () => set({ sort_by: v }) })),
              { label: s.sort_desc ? "↓ 내림차순" : "↑ 오름차순", on: false, title: "순서 바꾸기", act: () => set({ sort_desc: !s.sort_desc }) },
            ],
          },
          {
            kind: "chips",
            title: "보이는 파일",
            options: (
              [
                ["image", "사진"],
                ["video", "동영상"],
                ["pdf", "PDF"],
                ["doc", "문서"],
                ["other", "기타"],
              ] as const
            ).map(([k, label]) => ({ label, on: s.kinds[k], act: () => set({ kinds: { ...s.kinds, [k]: !s.kinds[k] } }) })),
          },
          { kind: "sep" },
          {
            icon: "sub",
            title: "하위 폴더 사진도 보기",
            desc: "폴더 안의 폴더까지 한 번에",
            checked: s.include_subfolders,
            act: () => set({ include_subfolders: !s.include_subfolders }),
          },
          { icon: "plusfolder", title: "다른 폴더 함께 보기…", desc: "여러 곳의 사진을 한 화면에서 고르고 정리", act: act("add_folders") },
          { icon: "info", title: "정보 칸", desc: "찍은 날 · 카메라 · 크기 · 남김/별점", checked: s.show_info, act: () => set({ show_info: !s.show_info }) },
          { icon: "hidden", title: "숨김 파일 보기", checked: s.show_hidden, act: () => set({ show_hidden: !s.show_hidden }) },
          { icon: "clock", title: "백그라운드 작업…", desc: "썸네일·분석 진행 보기 · 멈추기", act: act("bg_panel") },
        ],
      },
    ];
  });

  let light = $derived(store.settings.theme === "light");
</script>

<header class="toolbar" data-tauri-drag-region>
  <div class="nav">
    <button class="icon-btn" disabled={!store.canBack} onclick={() => store.back()} title="뒤로 ({M}[)" aria-label="뒤로">
      <Icon name="back" size={18} weight={1.8} />
    </button>
    <button class="icon-btn" disabled={!store.canForward} onclick={() => store.forward()} title="앞으로 ({M}])" aria-label="앞으로">
      <Icon name="forward" size={18} weight={1.8} />
    </button>
    <button class="icon-btn" disabled={!store.parent} onclick={() => store.up()} title="상위 폴더 ({M}↑)" aria-label="상위 폴더">
      <Icon name="up" size={18} weight={1.8} />
    </button>
  </div>

  <div class="crumbs" data-tauri-drag-region>
    {#each crumbs as c, i (i)}
      {#if i > 0}<span class="sep">›</span>{/if}
      {#if c.path}
        <button
          class="crumb"
          class:last={i === crumbs.length - 1}
          class:drop={store.dropOver === c.path}
          data-drop-path={c.path}
          onclick={() => store.open(c.path)}>{c.name}</button
        >
      {:else}
        <span class="sep">{c.name}</span>
      {/if}
    {/each}
  </div>
  {#if store.path}
    <button
      class="scope"
      class:on={!store.singleFolder}
      onclick={() => (store.scopeOpen = !store.scopeOpen)}
      title="보는 범위: 하위 폴더 사진도 보기, 다른 폴더 함께 보기"
    >
      <Icon name="sub" size={14} weight={1.8} />
      {scopeText}
      <Icon name="down" size={11} weight={2} />
    </button>
  {/if}

  <div class="groups">
    {#each groups as g (g.id)}
      <ToolMenu group={g} />
    {/each}
  </div>

  <div class="divider"></div>
  <button
    class="icon-btn big"
    onclick={() => set({ theme: light ? "dark" : "light" })}
    title={light ? "어두운 화면으로" : "밝은 화면으로"}
    aria-label={light ? "어두운 화면으로" : "밝은 화면으로"}
  >
    <Icon name={light ? "moon" : "sun"} size={18} weight={1.8} />
  </button>
  <button
    class="icon-btn big"
    class:on={store.settings.show_info}
    onclick={() => set({ show_info: !store.settings.show_info })}
    title="정보 칸 보이기·숨기기"
    aria-label="정보 칸"
    aria-pressed={store.settings.show_info}
  >
    <Icon name="info" size={18} weight={1.8} />
  </button>
</header>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 52px;
    padding: 0 10px;
    background: var(--panel);
    border-bottom: 1px solid var(--border);
  }
  .nav {
    display: flex;
    gap: 2px;
  }
  .nav .icon-btn,
  .icon-btn.big {
    width: 34px;
    height: 34px;
    border-radius: 8px;
  }
  .crumbs {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 2px;
    min-width: 60px;
    overflow: hidden;
    white-space: nowrap;
  }
  .crumb {
    padding: 4px 6px;
    border-radius: 5px;
    color: var(--text-dim);
    max-width: 200px;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .crumb:hover {
    background: var(--hover);
    color: var(--text);
  }
  .crumb.last {
    color: var(--text);
    font-weight: 600;
  }
  .crumb.drop {
    background: var(--accent-soft);
    outline: 1px dashed var(--accent);
  }
  .sep {
    color: var(--text-faint);
  }
  .scope {
    flex: none;
    display: flex;
    align-items: center;
    gap: 5px;
    height: 28px;
    padding: 0 10px;
    border-radius: 14px;
    border: 1px solid var(--border);
    font-size: 12px;
    color: var(--text-dim);
    white-space: nowrap;
  }
  .scope:hover {
    background: var(--hover);
    color: var(--text);
  }
  .scope.on {
    border-color: var(--accent);
    background: var(--accent-soft);
    color: var(--text);
  }
  .groups {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .divider {
    width: 1px;
    height: 24px;
    margin: 0 2px;
    background: var(--border);
  }
  .icon-btn.on {
    color: var(--accent);
    background: var(--accent-soft);
  }
  /* 창이 좁으면 묶음 이름을 숨기고 아이콘만 (이름은 툴팁으로) */
  @media (max-width: 1080px) {
    .groups :global(.label),
    .groups :global(.caret) {
      display: none;
    }
  }
</style>
