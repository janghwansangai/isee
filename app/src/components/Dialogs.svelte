<script lang="ts">
  import { open as openDialog } from "@tauri-apps/plugin-dialog";
  import { store } from "../lib/store.svelte";
  import { api, baseName, isInside, isMac, type FolderPeek } from "../lib/api";
  import ConvertValueDialog from "./ConvertValueDialog.svelte";
  import WatermarkDialog from "./WatermarkDialog.svelte";
  import BatchRenameDialog from "./BatchRenameDialog.svelte";

  let value = $state("");
  let input = $state<HTMLInputElement>();
  let busy = $state(false);
  /** 휴지통 확인 창: 다음부터 묻지 않기 */
  let never = $state(false);
  let okBtn = $state<HTMLButtonElement>();
  let cancelBtn = $state<HTMLButtonElement>();

  /** 지울 폴더 안에 든 것 한 줄 */
  function insideText(p: FolderPeek): string {
    const n = (v: number) => v.toLocaleString();
    const parts = [
      p.images ? `사진 ${n(p.images)}장` : "",
      p.files ? `다른 파일 ${n(p.files)}개` : "",
      p.dirs ? `하위 폴더 ${n(p.dirs)}개` : "",
    ].filter(Boolean);
    if (!parts.length) return "빈 폴더입니다.";
    return `폴더 안: ${parts.join(" · ")}${p.truncated ? " 넘게 (너무 많아 다 세지 못함)" : ""} — 모두 함께 갑니다.`;
  }

  // 대화상자가 열리면 입력칸을 채우고, 이름 바꾸기는 확장자를 뺀 부분만 선택한다
  $effect(() => {
    const d = store.dialog;
    if (!d) return;
    value = d.type === "rename" ? d.name : d.type === "newFolder" ? "새 폴더" : "";
    never = false;
    queueMicrotask(() => {
      // 휴지통 확인은 [휴지통으로] 단추에 포커스: Enter로 보내고 Esc로 취소.
      // 화면에 안 보이는 파일까지 지우게 되면 [취소]에 포커스를 둬서 Enter로 바로 지우지 않게 한다
      if (d.type === "confirmTrash") return (d.peek?.hidden ? cancelBtn : okBtn)?.focus();
      // 빠른 이동 폴더 창은 입력칸 대신 [완료] 단추가 묶여 있다
      const el: HTMLElement | undefined = input;
      if (!(el instanceof HTMLInputElement)) return el?.focus();
      el.focus();
      const dot = value.lastIndexOf(".");
      el.setSelectionRange(0, d.type === "rename" && dot > 0 ? dot : value.length);
    });
  });

  async function submit() {
    const d = store.dialog;
    if (!d || busy) return;
    busy = true;
    try {
      if (d.type === "rename") {
        if (value && value !== d.name) {
          const to = await api.rename(d.path, value);
          // 보고 있던 폴더(또는 그 상위)의 이름을 바꿨으면 바뀐 경로로 다시 연다 (왼쪽 폴더 목록에서)
          const cur = store.path;
          const inside = cur === d.path || isInside(d.path, cur);
          await store.open(inside ? to + cur.slice(d.path.length) : cur, { push: false, selectPath: inside ? undefined : to, keepScroll: !inside });
          store.treeTick++;
          store.showToast("이름을 바꿨습니다", { undo: true });
        }
      } else if (d.type === "newFolder") {
        const parent = d.parent ?? store.path;
        const p = await api.createFolder(parent, value || "새 폴더");
        store.treeReveal = parent;
        store.treeTick++;
        if (parent === store.path) await store.open(store.path, { push: false, selectPath: p });
        else store.showToast(`'${baseName(parent)}' 안에 '${baseName(p)}' 폴더를 만들었습니다`, { undo: true });
      }
      store.dialog = null;
    } catch (e) {
      store.showToast(String(e), { error: true });
    } finally {
      busy = false;
    }
  }

  /** 대화상자를 닫는다. 휴지통 확인 창이면 답(보냄/취소)을 돌려준다 */
  function close(ok = false) {
    const d = store.dialog;
    store.dialog = null;
    if (d?.type === "confirmTrash") d.resolve(ok);
  }

  function answerTrash(ok: boolean) {
    if (ok && never) store.setSettings({ confirm_trash: false });
    close(ok);
  }

  async function pick(n: number) {
    const p = await openDialog({ directory: true, title: `${n}번 빠른 이동 폴더` });
    if (typeof p === "string") await store.setQuickFolder(n, p);
  }

  // 맥 한글 입력기는 입력칸에 포커스가 있을 때 첫 클릭의 "누름"을 가져가서,
  // 버튼에는 "뗌"만 도착하고 클릭이 일어나지 않는다. 대화상자 안에서 누름 없이 뗌만 오면 클릭으로 처리한다.
  let pressed = false;
  function onDownCapture() {
    pressed = true;
  }
  function onUpCapture(e: PointerEvent) {
    if (!pressed && e.button === 0) {
      const b = (e.target as HTMLElement).closest("button");
      if (b && !b.disabled) b.click();
    }
    pressed = false;
  }

  function onKey(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.key === "Escape") close();
    if (e.key === "Enter" && (store.dialog?.type === "rename" || store.dialog?.type === "newFolder")) submit();
    // 단추에 포커스가 있으면 그 단추가 눌린다 (취소에서 Enter는 취소)
    const d = store.dialog;
    if (e.key === "Enter" && d?.type === "confirmTrash" && !d.peek?.hidden && !(e.target instanceof HTMLButtonElement)) {
      e.preventDefault();
      answerTrash(true);
    }
  }
</script>

{#if store.dialog}
  <div class="backdrop" onpointerdown={(e) => e.target === e.currentTarget && close()} role="presentation">
    <div
      class="dialog"
      class:wide={store.dialog.type === "watermark" || store.dialog.type === "batchRename"}
      role="dialog"
      aria-modal="true"
      tabindex="-1"
      onkeydown={onKey}
      onpointerdowncapture={onDownCapture}
      onpointerupcapture={onUpCapture}
    >
      {#if store.dialog.type === "rename"}
        <h3>이름 바꾸기</h3>
        <input type="text" bind:this={input} bind:value spellcheck="false" />
        <div class="actions">
          <button class="btn" onclick={() => (store.dialog = null)}>취소</button>
          <button class="btn primary" onclick={submit} disabled={busy}>바꾸기</button>
        </div>
      {:else if store.dialog.type === "newFolder"}
        <h3>새 폴더 <span class="where">· '{baseName(store.dialog.parent ?? store.path)}' 안에</span></h3>
        <input type="text" bind:this={input} bind:value spellcheck="false" />
        <div class="actions">
          <button class="btn" onclick={() => (store.dialog = null)}>취소</button>
          <button class="btn primary" onclick={submit} disabled={busy}>만들기</button>
        </div>
      {:else if store.dialog.type === "confirmTrash"}
        {@const d = store.dialog}
        <h3>휴지통으로 보낼까요?</h3>
        <p class="what">{d.head}</p>
        {#if d.names.length}
          <p class="names">{d.names.join(" · ")}{#if d.more > 0}<span>{` 외 ${d.more.toLocaleString()}개`}</span>{/if}</p>
        {/if}
        {#if d.peek}
          {@const p = d.peek}
          <p class="inside">{insideText(p)}</p>
          {#if p.hidden}
            {@const rest = p.hidden - p.hidden_names.length}
            <div class="warn" role="alert">
              <b>지금 화면에 안 보이는 파일 {p.hidden.toLocaleString()}개{p.truncated ? " 넘게" : ""}도 함께 지워집니다</b>
              <ul>
                {#each p.hidden_names as name (name)}<li title={name}>{name}</li>{/each}
                {#if rest > 0}<li class="rest">외 {rest.toLocaleString()}건</li>{/if}
              </ul>
              <span class="tip">보기 › 파일 종류에서 문서·기타 파일 등을 켜면 볼 수 있습니다.</span>
            </div>
          {/if}
        {/if}
        <p class="desc">
          {#if d.dirs && !d.peek}폴더 안의 사진과 파일도 모두 함께 갑니다.{/if}
          휴지통에서 되살릴 수 있고, 보낸 바로 뒤에는 {isMac ? "⌘" : "Ctrl+"}Z로 되돌릴 수 있습니다.
        </p>
        {#if d.ask}
          <label class="never">
            <input type="checkbox" bind:checked={never} />
            다음부터 묻지 않고 바로 휴지통으로
          </label>
          {#if never}<p class="hint">다시 묻게 하려면 메뉴 파일 › 휴지통으로 보내기 전에 묻기를 켜세요.</p>{/if}
        {:else}
          <p class="hint flat">묻기를 꺼 두었지만, 안 보이는 파일이 있어 이번만 묻습니다.</p>
        {/if}
        <div class="actions">
          <button class="btn" bind:this={cancelBtn} onclick={() => answerTrash(false)}>취소</button>
          <button class="btn danger" bind:this={okBtn} onclick={() => answerTrash(true)}>휴지통으로</button>
        </div>
      {:else if store.dialog.type === "convertValue"}
        <ConvertValueDialog kind={store.dialog.kind} paths={store.dialog.paths} />
      {:else if store.dialog.type === "watermark"}
        <WatermarkDialog paths={store.dialog.paths} />
      {:else if store.dialog.type === "batchRename"}
        <BatchRenameDialog paths={store.dialog.paths} />
      {:else if store.dialog.type === "quickFolders"}
        <h3>빠른 이동 폴더</h3>
        <p class="desc">사진을 보거나 고른 상태에서 숫자키를 누르면 그 폴더로 바로 옮깁니다. Shift+숫자는 복사합니다.</p>
        <div class="quick">
          {#each store.settings.quick_folders as q, i (i)}
            <div class="row">
              <span class="n">{i + 1}</span>
              <span class="path" title={q ?? ""}>{q ? baseName(q) : "지정 안 됨"}</span>
              <span class="full">{q ?? ""}</span>
              <button class="btn" onclick={() => pick(i + 1)}>선택…</button>
              <button class="btn" disabled={!q} onclick={() => store.setQuickFolder(i + 1, null)}>지우기</button>
            </div>
          {/each}
        </div>
        <div class="actions">
          <button class="btn primary" bind:this={input as never} onclick={() => (store.dialog = null)}>완료</button>
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 100;
    background: var(--overlay);
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 14vh;
  }
  .dialog {
    width: min(520px, calc(100vw - 32px));
    padding: 18px;
    border-radius: 10px;
    background: var(--panel-2);
    border: 1px solid var(--border);
    box-shadow: 0 20px 60px var(--shadow);
    outline: none;
  }
  .dialog.wide {
    width: min(860px, calc(100vw - 32px));
  }
  .dialog :global(h3) {
    margin: 0 0 12px;
    font-size: 14px;
  }
  .where {
    font-weight: normal;
    color: var(--text-dim);
  }
  .dialog :global(.desc) {
    margin: -4px 0 12px;
    color: var(--text-dim);
    font-size: 12px;
    line-height: 1.5;
  }
  input[type="text"] {
    width: 100%;
    padding: 7px 10px;
  }
  .what {
    margin: 0 0 6px;
    font-size: 14px;
    font-weight: 600;
    word-break: break-all;
  }
  .names {
    margin: 0 0 10px;
    font-size: 12px;
    color: var(--text-dim);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .names span {
    color: var(--text-faint);
  }
  .never {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-top: 14px;
    font-size: 12.5px;
    cursor: pointer;
  }
  .hint {
    margin: 6px 0 0 22px;
    font-size: 11.5px;
    color: var(--text-faint);
  }
  .hint.flat {
    margin: 10px 0 0;
  }
  .inside {
    margin: 0 0 10px;
    font-size: 12.5px;
  }
  .warn {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0 0 12px;
    padding: 10px 12px;
    border-radius: 8px;
    border: 1px solid var(--danger-border);
    background: var(--danger-bg);
    font-size: 12.5px;
  }
  .warn b {
    color: var(--danger-text);
  }
  .warn ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .warn li {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    word-break: break-all;
  }
  .warn li.rest {
    color: var(--text-dim);
  }
  .warn .tip {
    font-size: 11.5px;
    color: var(--text-dim);
  }
  .dialog :global(.actions) {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 16px;
  }
  .quick {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .row {
    display: grid;
    grid-template-columns: 22px 140px 1fr auto auto;
    align-items: center;
    gap: 8px;
  }
  .n {
    text-align: center;
    font-weight: 600;
    color: var(--accent);
  }
  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .full {
    font-size: 11px;
    color: var(--text-faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    direction: rtl;
    text-align: left;
  }
  .row .btn {
    padding: 3px 9px;
    font-size: 12px;
  }
</style>
