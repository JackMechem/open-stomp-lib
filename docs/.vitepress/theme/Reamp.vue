<script lang="ts">
import dataUrl from "../../../tools/pedalsim/reamp_compare/session2.json?url";

// shared by every chart on the page: the data (fetched once) and the tooltip
let loading: Promise<any> | null = null;
const load = () => (loading ??= fetch(dataUrl).then((r) => r.json()));
let tip: HTMLDivElement | null = null;
</script>

<script setup lang="ts">
// One chart or table of the re-amp comparison (tools/pedalsim/reamp_compare), drawn inline on a docs page:
// <Reamp part="tiles" />, "spectrum", "diff", "error", "heatmap", "dynamics", "levels", "bands" or "method".
// The drawing code is ported from reamp_compare/template.html (the standalone page), minus its audio player.
import { onMounted, onBeforeUnmount, ref, watch } from "vue";
import { useData } from "vitepress";
const props = defineProps<{ part: string }>();
const root = ref<HTMLElement | null>(null);
const { isDark } = useData();

let D: any = null;

const NS = "http://www.w3.org/2000/svg";
const css = (v: string) => getComputedStyle(document.documentElement).getPropertyValue(v).trim();
const COLOR: Record<string, string> = { ref: "--rc-ref", di: "--rc-di", new: "--rc-new", vendor: "--rc-vendor", old: "--rc-old", ori: "--rc-ori" };
const col = (k: string) => css(COLOR[k] || "--rc-ori");
const el = (tag: string, attrs: Record<string, any> = {}, parent?: Element) => {
  const e = document.createElementNS(NS, tag);
  for (const k in attrs) e.setAttribute(k, attrs[k]);
  if (parent) parent.appendChild(e);
  return e;
};
const h = (tag: string, cls?: string, text?: string) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text != null) e.textContent = text;
  return e;
};
const key = (k: string, thick = false) => {
  const i = h("i", "rc-key");
  i.style.background = col(k);
  if (thick) i.style.height = "3px";
  return i;
};
const fmtHz = (f: number) => (f >= 1000 ? (f / 1000).toFixed(f >= 10000 ? 0 : 1).replace(/\.0$/, "") + " kHz" : Math.round(f) + " Hz");
const fmtT = (t: number) => { const m = Math.floor(t / 60), s = t - m * 60; return m + ":" + (s < 10 ? "0" : "") + s.toFixed(1); };
const fmtDb = (v: number | null) => (v == null ? "–" : (v > 0 ? "+" : "") + v.toFixed(1) + " dB");
const fTicks = [31.5, 63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
const fTickFmt = (f: number) => (f >= 1000 ? f / 1000 + "k" : String(f));

const label = (k: string) => (k === "di" ? D.di_label || "DI" : D.takes.find((t: any[]) => t[0] === k)?.[2] ?? k);
const short = (k: string) => D.shorts?.[k] || label(k);
const cmp = () => D.cmp as string[];
const all = () => ["ref", ...cmp()];

function showTip(ev: PointerEvent, head: string, rows: [string, string, string][]) {
  if (!tip) { tip = h("div", "rc-tip") as HTMLDivElement; document.body.appendChild(tip); }
  tip.replaceChildren(h("div", "h", head));
  for (const [c, lab, value] of rows) {
    const r = h("div", "r"), s = h("span");
    if (c) { const i = h("i", "rc-key"); i.style.background = c; s.appendChild(i); }
    s.appendChild(document.createTextNode(lab));
    r.append(h("b", undefined, value), s);
    tip.appendChild(r);
  }
  tip.style.display = "block";
  const w = tip.offsetWidth, ht = tip.offsetHeight;
  let x = ev.clientX + 14, y = ev.clientY + 14;
  if (x + w > innerWidth - 8) x = ev.clientX - w - 14;
  if (y + ht > innerHeight - 8) y = ev.clientY - ht - 14;
  tip.style.left = x + "px";
  tip.style.top = y + "px";
}
const hideTip = () => { if (tip) tip.style.display = "none"; };

function legend(box: HTMLElement, keys: string[]) {
  const lg = h("div", "rc-legend");
  for (const k of keys) { const s = h("span"); s.append(key(k, k === "ref"), document.createTextNode(label(k))); lg.appendChild(s); }
  box.appendChild(lg);
}

function lineChart(host: HTMLElement, o: any) {
  const W = host.clientWidth || 600, H = o.height || 280;
  const m = { l: 46, r: o.directLabels ? 104 : 14, t: 10, b: o.xTitle ? 38 : 24 };
  if (W < 520) m.r = 14;
  const iw = W - m.l - m.r, ih = H - m.t - m.b;
  const svg = el("svg", { viewBox: `0 0 ${W} ${H}`, height: H, role: "img", "aria-label": o.aria }, host) as SVGSVGElement;
  const [x0, x1] = o.xDomain, [y0, y1] = o.yDomain;
  const X = o.xLog
    ? (v: number) => m.l + ((Math.log(v) - Math.log(x0)) / (Math.log(x1) - Math.log(x0))) * iw
    : (v: number) => m.l + ((v - x0) / (x1 - x0)) * iw;
  const Y = (v: number) => m.t + (1 - (Math.max(y0, Math.min(y1, v)) - y0) / (y1 - y0)) * ih;
  for (const [a, b] of o.shade || []) el("rect", { x: X(a), y: m.t, width: Math.max(0, X(b) - X(a)), height: ih, fill: css("--rc-shade") }, svg);
  for (const t of o.yTicks) {
    const zero = t === 0 && o.zeroLine;
    el("line", { x1: m.l, x2: m.l + iw, y1: Y(t), y2: Y(t), stroke: css(zero ? "--rc-axis" : "--rc-grid"), "stroke-width": zero ? 1.5 : 1 }, svg);
    el("text", { x: m.l - 8, y: Y(t) + 4, "text-anchor": "end" }, svg).textContent = (o.yFmt || String)(t);
  }
  for (const t of o.xTicks) {
    if (t < x0 || t > x1) continue;
    el("line", { x1: X(t), x2: X(t), y1: m.t, y2: m.t + ih, stroke: css("--rc-grid") }, svg);
    el("text", { x: X(t), y: m.t + ih + 16, "text-anchor": "middle" }, svg).textContent = (o.xFmt || String)(t);
  }
  if (o.xTitle) el("text", { x: m.l + iw / 2, y: H - 4, "text-anchor": "middle" }, svg).textContent = o.xTitle;
  el("line", { x1: m.l, x2: m.l + iw, y1: m.t + ih, y2: m.t + ih, stroke: css("--rc-axis") }, svg);
  const ends: { y: number; text: string }[] = [];
  for (const s of o.series) {
    let d = "", pen = false;
    o.x.forEach((xv: number, i: number) => {
      const v = s.values[i];
      if (v == null || xv < x0 || xv > x1) { pen = false; return; }
      d += (pen ? "L" : "M") + X(xv).toFixed(1) + "," + Y(v).toFixed(1);
      pen = true;
    });
    el("path", { d, fill: "none", stroke: col(s.key), "stroke-width": s.key === "ref" ? 2.5 : 2, "stroke-linejoin": "round", "stroke-linecap": "round" }, svg);
    if (o.directLabels && W >= 520) {
      let j = o.x.length - 1;
      while (j > 0 && (s.values[j] == null || o.x[j] > x1)) j--;
      ends.push({ y: Y(s.values[j]), text: s.short });
    }
  }
  ends.sort((a, b) => a.y - b.y);
  for (let i = 1; i < ends.length; i++) if (ends[i].y - ends[i - 1].y < 14) ends[i].y = ends[i - 1].y + 14;
  for (const e of ends) { const t = el("text", { x: m.l + iw + 8, y: e.y + 4 }, svg); t.textContent = e.text; (t as SVGElement).style.fill = css("--rc-ink-2"); }
  const cross = el("line", { y1: m.t, y2: m.t + ih, stroke: css("--rc-axis"), "stroke-width": 1, opacity: 0 }, svg);
  const dots = o.series.map((s: any) => el("circle", { r: 4, fill: col(s.key), stroke: css("--rc-surface"), "stroke-width": 2, opacity: 0 }, svg));
  const hit = el("rect", { x: m.l, y: 0, width: iw, height: H, fill: "transparent" }, svg);
  const nearest = (px: number) => {
    let best = -1, bd = Infinity;
    o.x.forEach((xv: number, i: number) => { if (xv < x0 || xv > x1) return; const dd = Math.abs(X(xv) - px); if (dd < bd) { bd = dd; best = i; } });
    return best;
  };
  hit.addEventListener("pointermove", (ev: any) => {
    const r = svg.getBoundingClientRect(), i = nearest(((ev.clientX - r.left) * W) / r.width);
    if (i < 0) return;
    cross.setAttribute("x1", String(X(o.x[i]))); cross.setAttribute("x2", String(X(o.x[i]))); cross.setAttribute("opacity", "1");
    o.series.forEach((s: any, k: number) => {
      const v = s.values[i];
      dots[k].setAttribute("opacity", v == null ? "0" : "1");
      if (v != null) { dots[k].setAttribute("cx", String(X(o.x[i]))); dots[k].setAttribute("cy", String(Y(v))); }
    });
    showTip(ev, o.tipHead(o.x[i]), o.series.map((s: any) => [col(s.key), s.short, s.values[i] == null ? "–" : (o.tipFmt || fmtDb)(s.values[i])]));
  });
  hit.addEventListener("pointerleave", () => { cross.setAttribute("opacity", "0"); dots.forEach((d: Element) => d.setAttribute("opacity", "0")); hideTip(); });
  if (o.after) o.after(svg, X, Y, m, iw, ih, W);
}

function quietRanges() {
  const c = D.centres, out: [number, number][] = [];
  let s: number | null = null;
  c.forEach((f: number, i: number) => {
    const q = D.ltas.ref[i] < -60;
    if (q && s == null) s = i;
    if (!q && s != null) { out.push([c[Math.max(0, s - 1)], f]); s = null; }
  });
  if (s != null) out.push([c[Math.max(0, s - 1)], 18000]);
  return out;
}

function tiles(box: HTMLElement) {
  const grid = h("div", "rc-tiles");
  const mk = (title: string, val: (k: string) => string, note: string) => {
    const t = h("div", "rc-tile");
    t.appendChild(h("div", "k", title));
    const pair = h("div", "pair");
    for (const k of cmp()) {
      const w = h("div"), who = h("div", "who");
      who.append(key(k), document.createTextNode(short(k)));
      w.append(h("div", "v", val(k)), who);
      pair.appendChild(w);
    }
    t.append(pair, h("div", "note", note));
    grid.appendChild(t);
  };
  mk("Overall tone", (k) => D.ltas_err[k].toFixed(1) + " dB", "40 Hz – 10 kHz, long-term spectrum");
  mk("Low end", (k) => D.low_err[k].toFixed(1) + " dB", "40–160 Hz, long-term spectrum");
  mk("Moment to moment", (k) => D.err_median[k].toFixed(1) + " dB", "median of 100 ms windows");
  mk("Closer to the original", (k) => Math.round((100 * D.closest[k]) / D.frames_compared) + "%", "share of the recording");
  box.appendChild(grid);
}

function heatmap(box: HTMLElement) {
  const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
  const hex = (s: string) => { s = s.replace("#", ""); return [0, 2, 4].map((i) => parseInt(s.slice(i, i + 2), 16)); };
  const mix = (c1: string, c2: string, t: number) => { const a = hex(c1), b = hex(c2); return `rgb(${a.map((v, i) => Math.round(lerp(v, b[i], t))).join(",")})`; };
  const diverge = (v: number) => { const t = Math.max(-1, Math.min(1, v / 12)); return t < 0 ? mix(css("--rc-div-mid"), css("--rc-div-neg"), -t) : mix(css("--rc-div-mid"), css("--rc-div-pos"), t); };
  const seq = (v: number) => mix(css("--rc-seq-lo"), css("--rc-seq-hi"), Math.pow(Math.max(0, Math.min(1, (v + 60) / 60)), 1.3));
  const rows: [string, string, (v: number) => string][] = [["ref", "Original", seq], ...cmp().map((k) => [k, short(k), diverge] as [string, string, (v: number) => string])];
  const F = D.third, dt = D.heat_dt;
  for (const [k, lab, color] of rows) {
    const r = h("div", "rc-heatrow"), l = h("div", "lab");
    l.append(key(k), document.createTextNode(lab));
    const c = document.createElement("canvas");
    r.append(l, c);
    box.appendChild(r);
    const M = D.heat[k], nb = M.length, nt = M[0].length;
    const dpr = devicePixelRatio || 1, W = c.clientWidth || 600, H = c.clientHeight || 110;
    c.width = W * dpr; c.height = H * dpr;
    const g = c.getContext("2d")!;
    g.scale(dpr, dpr);
    g.fillStyle = css("--rc-surface-2"); g.fillRect(0, 0, W, H);
    const cw = W / nt, ch = H / nb;
    for (let b = 0; b < nb; b++) for (let j = 0; j < nt; j++) {
      const v = M[b][j];
      if (v == null || (k === "ref" && v <= -60)) continue;
      g.fillStyle = color(v);
      g.fillRect(j * cw, H - (b + 1) * ch, cw + 0.6, ch + 0.4);
    }
    g.fillStyle = css("--rc-muted"); g.font = "10px system-ui";
    for (const f of [100, 1000, 10000]) { const b = F.findIndex((x: number) => x >= f * 0.99); if (b >= 0) g.fillText(fTickFmt(f), 3, H - b * ch - 2); }
    c.addEventListener("pointermove", (ev) => {
      const rc = c.getBoundingClientRect();
      const j = Math.floor(((ev.clientX - rc.left) / rc.width) * nt), b = nb - 1 - Math.floor(((ev.clientY - rc.top) / rc.height) * nb);
      if (j < 0 || j >= nt || b < 0 || b >= nb) return;
      showTip(ev, `${fmtT(j * dt)} · ${fmtHz(F[b])}`, rows.map(([kk, lb]) => {
        const v = D.heat[kk][b][j];
        return [col(kk), lb, v == null || (kk === "ref" && v <= -60) ? "silent" : kk === "ref" ? v.toFixed(0) + " dB" : fmtDb(v)];
      }));
    });
    c.addEventListener("pointerleave", hideTip);
  }
  const sc = h("div", "rc-scale");
  const bar = (stops: string[], a: string, b: string, mid: string) => {
    const s = h("span"), g = h("span", "bar");
    g.style.background = `linear-gradient(90deg, ${stops.join(",")})`;
    s.append(h("span", undefined, a), g, h("span", undefined, b), h("span", undefined, mid));
    sc.appendChild(s);
  };
  bar([css("--rc-div-neg"), css("--rc-div-mid"), css("--rc-div-pos")], "−12 dB quieter", "+12 dB louder", "(differences)");
  bar([seq(-60), seq(-30), seq(0)], "−60 dB", "loudest", "(original level)");
  box.appendChild(sc);
}

function table(box: HTMLElement, head: string[], rows: (string | HTMLElement)[][], bold?: (r: number, c: number) => boolean) {
  const wrap = h("div", "rc-scroll"), t = h("table", "rc-table"), tr = h("tr");
  head.forEach((x) => tr.appendChild(h("th", undefined, x)));
  t.appendChild(tr);
  rows.forEach((row, ri) => {
    const r = h("tr");
    row.forEach((v, ci) => {
      const td = h("td");
      if (typeof v === "string") td.textContent = v; else td.appendChild(v);
      if (bold?.(ri, ci)) td.className = "best";
      r.appendChild(td);
    });
    t.appendChild(r);
  });
  wrap.appendChild(t);
  box.appendChild(wrap);
}

function named(k: string) {
  const s = h("span");
  s.append(key(k), document.createTextNode(label(k)));
  return s;
}

function draw() {
  const box = root.value;
  if (!box || !D) return;
  box.replaceChildren();
  const c = D.centres, t = D.t_pool, dur = D.duration;
  const tTicks: number[] = [];
  for (let x = 0; x <= dur; x += 30) tTicks.push(x);
  const fmtMin = (v: number) => fmtT(v).replace(/\.\d$/, "");
  const host = () => { const d = h("div", "rc-chart"); box.appendChild(d); return d; };
  switch (props.part) {
    case "tiles":
      return tiles(box);
    case "spectrum":
      legend(box, all());
      return lineChart(host(), {
        aria: "Long-term spectra", x: c, xLog: true, xDomain: [25, 18000], yDomain: [-115, 5], height: 320,
        yTicks: [-100, -80, -60, -40, -20, 0], shade: quietRanges(), xTicks: fTicks, xFmt: fTickFmt, yFmt: (v: number) => v + " dB",
        xTitle: "Frequency (Hz)", directLabels: true, series: all().map((k) => ({ key: k, values: D.ltas[k], short: short(k) })),
        tipHead: fmtHz, tipFmt: (v: number) => v.toFixed(1) + " dB",
      });
    case "diff":
      legend(box, cmp());
      return lineChart(host(), {
        aria: "Difference from the original by frequency", x: c, xLog: true, xDomain: [25, 18000], yDomain: [-20, 15],
        yTicks: [-20, -15, -10, -5, 0, 5, 10, 15], zeroLine: true, xTicks: fTicks, xFmt: fTickFmt,
        yFmt: (v: number) => (v > 0 ? "+" : "") + v + " dB", xTitle: "Frequency (Hz)", directLabels: true, shade: quietRanges(),
        series: cmp().map((k) => ({ key: k, values: D.ltas_diff[k], short: short(k) })), tipHead: fmtHz,
      });
    case "error":
      legend(box, cmp());
      lineChart(host(), {
        aria: "Error over time", x: t, xDomain: [0, dur], yDomain: [0, 14], yTicks: [0, 2, 4, 6, 8, 10, 12, 14],
        xTicks: tTicks, xFmt: fmtMin, yFmt: (v: number) => v + " dB", directLabels: true, height: 240,
        series: cmp().map((k) => ({ key: k, values: D.err_series[k], short: short(k) })),
        tipHead: (v: number) => fmtT(v), tipFmt: (v: number) => v.toFixed(1) + " dB",
      });
      return lineChart(host(), {
        aria: "DI input level", x: t, xDomain: [0, dur], yDomain: [-75, 0], yTicks: [-60, -40, -20, 0], xTicks: tTicks, xFmt: fmtMin,
        yFmt: (v: number) => v + " dB", directLabels: true, height: 150, xTitle: "Time (m:ss): DI peak level per 0.5 s",
        series: [{ key: "di", values: D.di_series, short: "DI level" }], tipHead: (v: number) => fmtT(v), tipFmt: (v: number) => v.toFixed(1) + " dB",
      });
    case "heatmap":
      return heatmap(box);
    case "dynamics":
      legend(box, all());
      return lineChart(host(), {
        aria: "Output level against input level", x: D.dyn.x, xDomain: [D.dyn.x[0], D.dyn.x[D.dyn.x.length - 1]], yDomain: [-58, -10],
        yTicks: [-55, -45, -35, -25, -15], xTicks: D.dyn.x.filter((_: number, i: number) => i % 3 === 0), xFmt: (v: number) => v.toFixed(0),
        yFmt: (v: number) => v + " dB", xTitle: "DI input level (dBFS, 50 ms rms)", height: 260,
        series: all().map((k) => ({ key: k, values: D.dyn[k], short: short(k) })),
        tipHead: (v: number) => "input " + v.toFixed(0) + " dBFS", tipFmt: (v: number) => v.toFixed(1) + " dB",
      });
    case "levels": {
      const S = D.summary;
      return table(box, ["", "RMS", "Peak", "Crest", "Clipped samples", "Offset vs DI", "Matching gain"], ["di", "ref", ...cmp()].map((k) => {
        const s = S[k];
        return [named(k), s.rms_dbfs.toFixed(1) + " dBFS", s.peak_dbfs.toFixed(1) + " dBFS", s.crest_db.toFixed(1) + " dB", String(s.clip_samples),
          s.offset_ms == null ? "–" : s.offset_ms.toFixed(1) + " ms", s.gain_db == null ? "–" : fmtDb(s.gain_db)];
      }));
    }
    case "bands": {
      const rows: string[][] = [], best: number[] = [];
      D.third.forEach((f: number, i: number) => {
        const abs = cmp().map((k) => D.band_abs[k][i]);
        if (abs.every((v: number | null) => v == null)) return;
        best.push(abs.indexOf(Math.min(...abs.filter((v: number | null) => v != null))));
        rows.push([fmtHz(f), ...cmp().map((k) => fmtDb(D.band_bias[k][i])), ...abs.map((v: number | null) => (v == null ? "–" : v.toFixed(1) + " dB"))]);
      });
      const n = cmp().length;
      return table(box, ["Band", ...cmp().map((k) => short(k) + " bias"), ...cmp().map((k) => short(k) + " typical error")], rows,
        (r, ci) => ci > n && ci - n - 1 === best[r]);
    }
    case "method": {
      const ul = h("ul");
      for (const m of D.method) ul.appendChild(h("li", undefined, m));
      return box.appendChild(ul);
    }
  }
}

let resizeTimer: ReturnType<typeof setTimeout> | undefined;
const onResize = () => { clearTimeout(resizeTimer); resizeTimer = setTimeout(draw, 120); };
onMounted(async () => {
  D = await load();
  draw();
  addEventListener("resize", onResize);
});
onBeforeUnmount(() => { removeEventListener("resize", onResize); hideTip(); });
// the colours come from CSS variables that change with the theme
watch(isDark, () => requestAnimationFrame(draw));
</script>

<template>
  <div ref="root" class="rc" :class="`rc-${part}`" />
</template>
