<script lang="ts">
  // 화면 한 부분에서 오류가 나도 앱 전체가 빈 화면이 되지 않게 감싼다 (예: 0.1.13까지 위치 정보가 깨진 사진 하나로 전체가 비었음).
  // 그 부분만 "보여 주지 못했습니다"로 바꾸고, 오류는 엔진 기록(오류 신고에 붙는 errors.log)에 남긴다.
  import type { Snippet } from "svelte";
  import { invoke } from "@tauri-apps/api/core";

  let {
    name,
    onclose,
    overlay = false,
    children,
  }: { name: string; onclose?: () => void; overlay?: boolean; children: Snippet } = $props();

  function report(e: unknown) {
    const msg = String((e as Error)?.stack ?? e);
    invoke("perf_log", { label: `화면 오류(${name}): ${msg}`, ms: 0 }).catch(() => undefined);
  }
</script>

<svelte:boundary onerror={report}>
  {@render children()}
  {#snippet failed(_error, reset)}
    <div class="failed" class:overlay role="alert">
      <b>{name}을(를) 보여 주지 못했습니다</b>
      <span>다시 시도해도 같으면 도움말 › 오류 신고로 알려 주세요.</span>
      <div class="row">
        <button class="btn" onclick={reset}>다시 시도</button>
        {#if onclose}<button class="btn" onclick={onclose}>닫기</button>{/if}
      </div>
    </div>
  {/snippet}
</svelte:boundary>

<style>
  .failed {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 16px;
    text-align: center;
    font-size: 12px;
    color: var(--text-dim);
    background: var(--panel);
  }
  .failed.overlay {
    position: fixed;
    inset: 0;
    z-index: 70;
    background: var(--bg);
  }
  .failed b {
    font-size: 13px;
    color: var(--text);
  }
  .row {
    display: flex;
    gap: 8px;
  }
</style>
