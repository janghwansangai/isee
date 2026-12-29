<script lang="ts">
  let { name, size = 16, fill = false, weight = 1.7 }: { name: string; size?: number; fill?: boolean; weight?: number } = $props();

  // 24×24 격자, 선 아이콘
  const paths: Record<string, string> = {
    dir: "M3 7.5A1.5 1.5 0 0 1 4.5 6h4.4l1.8 2h8.8A1.5 1.5 0 0 1 21 9.5v8A1.5 1.5 0 0 1 19.5 19h-15A1.5 1.5 0 0 1 3 17.5z",
    image: "M4 5h16v14H4z M4 16l4.5-4.5 3.5 3.5 2.5-2.5L20 17 M15.5 9.5a1.5 1.5 0 1 0 0 .01",
    video: "M4 6h12v12H4z M16 10l4-2.5v9L16 14",
    pdf: "M6 3h8l4 4v14H6z M14 3v4h4 M8.5 15.5h7 M8.5 12h7",
    doc: "M6 3h8l4 4v14H6z M14 3v4h4 M8.5 11h7 M8.5 14h7 M8.5 17h5",
    other: "M6 3h8l4 4v14H6z M14 3v4h4",
    home: "M4 11l8-6.5 8 6.5 M6 9.5V19h4.5v-5h3v5H18V9.5",
    desktop: "M3.5 5h17v11h-17z M9 20h6 M12 16v4",
    pictures: "M4 5h16v14H4z M4 16l4.5-4.5 3.5 3.5 2.5-2.5L20 17 M15.5 9.5a1.5 1.5 0 1 0 0 .01",
    downloads: "M12 4v11 M7.5 10.5 12 15l4.5-4.5 M5 19.5h14",
    documents: "M6 3h8l4 4v14H6z M14 3v4h4",
    volume: "M3.5 13.5h17v5h-17z M5 13.5l2-7.5h10l2 7.5 M17 16h.01",
    cloud: "M7 18.5a4 4 0 0 1-.6-7.95A5.5 5.5 0 0 1 17 9a3.75 3.75 0 0 1 .5 7.5z",
    back: "M15 5l-7 7 7 7",
    forward: "M9 5l7 7-7 7",
    up: "M5 15l7-7 7 7",
    chevron: "M9 6l6 6-6 6",
    info: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z M12 11v5.5 M12 7.6v.01",
    close: "M6 6l12 12 M18 6L6 18",
    trash: "M4.5 7h15 M9.5 7V4.5h5V7 M6.5 7l1 13h9l1-13",
    bolt: "M13 3L5 13.5h6L10 21l8-10.5h-6z",
    sort: "M7 5v14 M4 16l3 3 3-3 M17 19V5 M14 8l3-3 3 3",
    grid: "M4.5 4.5h6v6h-6z M13.5 4.5h6v6h-6z M4.5 13.5h6v6h-6z M13.5 13.5h6v6h-6z",
    list: "M4 6.5h.01 M8 6.5h12 M4 12h.01 M8 12h12 M4 17.5h.01 M8 17.5h12",
    // ───── 기능 아이콘 (묶음: 고르기 · 정리 · 만들기 · 보기) ─────
    flag: "M5 21V4 M5 4h11l-2 4 2 4H5",
    check: "M5 12.5l4.5 4.5L19 7.5",
    x: "M6 6l12 12 M18 6L6 18",
    star: "M12 3.5l2.6 5.3 5.9.9-4.3 4.1 1 5.8L12 16.9l-5.2 2.7 1-5.8-4.3-4.1 5.9-.9z",
    compare: "M3 5h8v14H3z M13 5h8v14h-8z",
    filter: "M4 5h16l-6 7.5V19l-4-2v-4.5z",
    layers: "M12 3l9 5-9 5-9-5z M3 13l9 5 9-5",
    similar: "M8 8h12v12H8z M4 16V4h12",
    person: "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8z M4.5 20a7.5 7.5 0 0 1 15 0",
    calendar: "M4 6h16v14H4z M4 10h16 M8 3v4 M16 3v4 M9 14h2 M13 14h2 M9 17h2",
    month: "M4 6h16v14H4z M4 10h16 M8 3v4 M16 3v4 M8 14h8v3H8z",
    rename: "M3 18l4-12 4 12 M4.5 14h5 M14 9h7 M14 13h7 M14 17h5",
    quick: "M3 7.5A1.5 1.5 0 0 1 4.5 6h4.4l1.8 2h8.8A1.5 1.5 0 0 1 21 9.5v8A1.5 1.5 0 0 1 19.5 19h-15A1.5 1.5 0 0 1 3 17.5z M11 12.5l1.5-1v5",
    newfolder: "M3 7.5A1.5 1.5 0 0 1 4.5 6h4.4l1.8 2h8.8A1.5 1.5 0 0 1 21 9.5v8A1.5 1.5 0 0 1 19.5 19h-15A1.5 1.5 0 0 1 3 17.5z M12 11v5 M9.5 13.5h5",
    make: "M4 20h16 M6 16l9.5-9.5 3 3L9 19H6z",
    adjust: "M4 7h10 M18 7h2 M4 17h4 M12 17h8 M16 5v4 M10 15v4",
    rotate: "M20 12a8 8 0 1 1-2.3-5.6 M20 4v5h-5",
    resize: "M4 10V4h6 M20 14v6h-6 M4 4l7 7 M20 20l-7-7",
    convert: "M6 3h8l4 4v5 M14 3v4h4 M6 3v18h5 M14 17h7 M18 14l3 3-3 3",
    compress: "M12 3v6 M9 6l3 3 3-3 M12 21v-6 M9 18l3-3 3 3 M4 12h16",
    share: "M12 15V3 M7.5 7.5 12 3l4.5 4.5 M5 13v7h14v-7",
    drop: "M12 3s6 7 6 11a6 6 0 0 1-12 0c0-4 6-11 6-11z",
    print: "M7 9V3h10v6 M7 17H4v-8h16v8h-3 M7 14h10v7H7z",
    move: "M3 7.5A1.5 1.5 0 0 1 4.5 6h4.4l1.8 2h8.8A1.5 1.5 0 0 1 21 9.5v8A1.5 1.5 0 0 1 19.5 19h-15A1.5 1.5 0 0 1 3 17.5z M9.5 13.5h6 M13 11l2.5 2.5L13 16",
    copy: "M8 8h12v12H8z M16 8V4H4v12h4",
    eye: "M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
    sub: "M4 5h7 M4 5v14h7 M8 12h3 M14 9h6v6h-6z M14 17h6",
    clock: "M12 7v5l3 2 M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
    sun: "M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8z M12 2.5v2 M12 19.5v2 M4.6 4.6l1.4 1.4 M18 18l1.4 1.4 M2.5 12h2 M19.5 12h2 M4.6 19.4L6 18 M18 6l1.4-1.4",
    moon: "M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z",
    down: "M6 9l6 6 6-6",
    more: "M5 12h.01 M12 12h.01 M19 12h.01",
    plusfolder: "M3 7.5A1.5 1.5 0 0 1 4.5 6h4.4l1.8 2h8.8A1.5 1.5 0 0 1 21 9.5v8A1.5 1.5 0 0 1 19.5 19h-15A1.5 1.5 0 0 1 3 17.5z M15.5 11v5 M13 13.5h5",
    hidden: "M3 3l18 18 M10.6 6.1A9.8 9.8 0 0 1 12 6c6 0 9.5 6 9.5 6a16 16 0 0 1-2.6 3.3 M6.6 6.6C4 8.2 2.5 12 2.5 12s3.5 6 9.5 6c1.6 0 3-.4 4.3-1",
    speed: "M12 14l4-5 M4 18a9 9 0 1 1 16 0",
    fit: "M4 9V4h5 M15 4h5v5 M20 15v5h-5 M9 20H4v-5",
  };
  let d = $derived(paths[name] ?? paths.other);
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill={fill ? "currentColor" : "none"}
  stroke="currentColor"
  stroke-width={weight}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path {d} />
</svg>
