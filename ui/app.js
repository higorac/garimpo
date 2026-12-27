/* Garimpo — interface
 * Fala com o núcleo em Rust via window.__TAURI__ (withGlobalTauri).
 */
const T = window.__TAURI__;
const invoke = (cmd, args) => T.core.invoke(cmd, args);
const listen = (ev, cb) => T.event.listen(ev, cb);

// ---------------------------------------------------------------------------
// Ícones (traço, 24x24, herdam a cor do texto)
// ---------------------------------------------------------------------------
const P = (d) => `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">${d}</svg>`;
const ICONS = {
  home: P('<path d="M3 10.5 12 3l9 7.5"/><path d="M5 9.5V20h5v-6h4v6h5V9.5"/>'),
  folder: P('<path d="M3 7.5A2.5 2.5 0 0 1 5.5 5H9l2 2.2h7.5A2.5 2.5 0 0 1 21 9.7v7.8a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5z"/>'),
  file: P('<path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z"/><path d="M14 3v5h5"/>'),
  compass: P('<circle cx="12" cy="12" r="9"/><path d="m15.5 8.5-2 5-5 2 2-5z"/>'),
  broom: P('<path d="M19 3 11.5 10.5"/><path d="M9.5 9.5 14.5 14.5"/><path d="M9.5 9.5c-2 0-4.5 1-5.5 4L3 21l7.5-1c3-1 4-3.5 4-5.5"/><path d="m6 17 2-2"/>'),
  search: P('<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>'),
  radar: P('<path d="M12 12 19 5"/><path d="M20.5 12A8.5 8.5 0 1 1 12 3.5"/><path d="M16.5 12A4.5 4.5 0 1 1 12 7.5"/><circle cx="12" cy="12" r="1"/>'),
  trash: P('<path d="M4 7h16"/><path d="M10 11v6M14 11v6"/><path d="M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12"/><path d="M9 7V4.5A1.5 1.5 0 0 1 10.5 3h3A1.5 1.5 0 0 1 15 4.5V7"/>'),
  external: P('<path d="M14 4h6v6"/><path d="M20 4 11 13"/><path d="M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4"/>'),
  enter: P('<path d="M5 12h13"/><path d="m13 6 6 6-6 6"/>'),
  up: P('<path d="M12 19V5"/><path d="m6 11 6-6 6 6"/>'),
  drive: P('<rect x="3" y="13" width="18" height="7" rx="2"/><path d="M5 13 7.5 5h9L19 13"/><circle cx="17" cy="16.5" r=".6" fill="currentColor"/>'),
  sparkle: P('<path d="M12 3v4M12 17v4M3 12h4M17 12h4"/><path d="m6 6 2.5 2.5M15.5 15.5 18 18M18 6l-2.5 2.5M8.5 15.5 6 18"/>'),
  info: P('<circle cx="12" cy="12" r="9"/><path d="M12 11v5"/><path d="M12 8h.01"/>'),
  alert: P('<path d="M10.3 4.2 2.8 17.5A2 2 0 0 0 4.5 20.5h15a2 2 0 0 0 1.7-3L13.7 4.2a2 2 0 0 0-3.4 0z"/><path d="M12 9.5v4"/><path d="M12 17h.01"/>'),
  lock: P('<rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7.5a4 4 0 0 1 8 0V11"/>'),
  clock: P('<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>'),
  stop: P('<rect x="6" y="6" width="12" height="12" rx="2.5"/>'),
  pie: P('<path d="M12 3v9h9"/><path d="M20.5 15.5A9 9 0 1 1 8.5 3.7"/>'),
  gear: P('<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/>'),
  palette: P('<path d="M12 3a9 9 0 1 0 0 18c1.1 0 2-.9 2-2 0-.5-.2-1-.5-1.3-.3-.4-.5-.8-.5-1.3 0-1.1.9-2 2-2h2.3A4.7 4.7 0 0 0 22 9.7C22 5.9 17.5 3 12 3z"/><circle cx="7.5" cy="11" r="1.2" fill="currentColor"/><circle cx="10" cy="7" r="1.2" fill="currentColor"/><circle cx="15" cy="7" r="1.2" fill="currentColor"/>'),
  checks: P('<rect x="3" y="3" width="18" height="18" rx="4"/><path d="m8 12 3 3 5-6"/>'),
  bolt: P('<path d="M13 2 4 14h7l-1 8 9-12h-7z"/>'),
  gamepad: P('<path d="M6 8h12a4 4 0 0 1 4 4v1a4 4 0 0 1-7 2.6l-.6-.6h-4.8l-.6.6A4 4 0 0 1 2 13v-1a4 4 0 0 1 4-4z"/><path d="M7 11v3M5.5 12.5h3"/><circle cx="16" cy="11.5" r=".6" fill="currentColor"/><circle cx="18" cy="13.5" r=".6" fill="currentColor"/>'),
  cube: P('<path d="M12 2.5 3.5 7v10l8.5 4.5 8.5-4.5V7z"/><path d="M3.5 7 12 11.5 20.5 7M12 11.5v10"/>'),
  code: P('<path d="m8 8-4 4 4 4M16 8l4 4-4 4M13.5 5l-3 14"/>'),
  archive: P('<rect x="3" y="4" width="18" height="5" rx="1.5"/><path d="M5 9v9a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V9"/><path d="M10 13h4"/>'),
  app: P('<rect x="3" y="3" width="7.5" height="7.5" rx="2"/><rect x="13.5" y="3" width="7.5" height="7.5" rx="2"/><rect x="3" y="13.5" width="7.5" height="7.5" rx="2"/><rect x="13.5" y="13.5" width="7.5" height="7.5" rx="2"/>'),
  image: P('<rect x="3" y="4" width="18" height="16" rx="2.5"/><circle cx="9" cy="10" r="1.8"/><path d="m21 16-5-5-9 9"/>'),
  download: P('<path d="M12 3v12"/><path d="m7 10 5 5 5-5"/><path d="M4 19h16"/>'),
  globe: P('<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/>'),
  chip: P('<rect x="6" y="6" width="12" height="12" rx="2"/><path d="M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4"/>'),
  film: P('<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M7 4v16M17 4v16M3 9h4M3 15h4M17 9h4M17 15h4"/>'),
  calendar: P('<rect x="3" y="5" width="18" height="16" rx="2.5"/><path d="M3 10h18M8 3v4M16 3v4"/>'),
  scan: P('<path d="M4 8V6a2 2 0 0 1 2-2h2M16 4h2a2 2 0 0 1 2 2v2M20 16v2a2 2 0 0 1-2 2h-2M8 20H6a2 2 0 0 1-2-2v-2"/><path d="M7 12h10"/>'),
  refresh: P('<path d="M20 11a8 8 0 1 0-2.3 5.7"/><path d="M20 4v7h-7"/>'),
  shield: P('<path d="M12 3 4 6v6c0 4.5 3.4 8.3 8 9 4.6-.7 8-4.5 8-9V6z"/>'),
  skull: P('<path d="M12 3a8 8 0 0 0-8 8c0 2.6 1.3 4.6 3 6v3h10v-3c1.7-1.4 3-3.4 3-6a8 8 0 0 0-8-8z"/><circle cx="9" cy="11.5" r="1.5"/><circle cx="15" cy="11.5" r="1.5"/><path d="M10 20v-2M14 20v-2"/>'),
  nugget: P('<path d="m5 14 3-7 6-2 5 4v5l-5 4H8z"/><path d="m8 7 3 4 8-2M11 11l-1 7"/>'),
};
const icon = (n) => `<span class="ico">${ICONS[n] || ''}</span>`;
function hydrateIcons(root = document) {
  root.querySelectorAll('[data-icon]').forEach((el) => { el.innerHTML = ICONS[el.dataset.icon] || ''; el.classList.add('ico'); });
}

// ---------------------------------------------------------------------------
// Formatação
// ---------------------------------------------------------------------------
const UNITS = ['B', 'KB', 'MB', 'GB', 'TB'];
function bytesParts(b) {
  b = Number(b) || 0;
  let i = 0, v = b;
  while (v >= 1024 && i < UNITS.length - 1) { v /= 1024; i++; }
  const digits = i === 0 ? 0 : v < 10 ? 2 : v < 100 ? 1 : 0;
  return [v.toLocaleString('pt-BR', { maximumFractionDigits: digits, minimumFractionDigits: i >= 3 && v < 100 ? 1 : 0 }), UNITS[i]];
}
const bytes = (b) => bytesParts(b).join(' ');
const int = (n) => (Number(n) || 0).toLocaleString('pt-BR');
function dur(ms) {
  const s = ms / 1000;
  if (s < 60) return s.toLocaleString('pt-BR', { maximumFractionDigits: 1 }) + ' s';
  return `${Math.floor(s / 60)} min ${Math.round(s % 60)} s`;
}
function ago(ts) {
  if (!ts) return '';
  const d = Math.max(0, Date.now() / 1000 - ts);
  if (d < 60) return 'agora mesmo';
  if (d < 3600) return `há ${Math.floor(d / 60)} min`;
  if (d < 86400) return `há ${Math.floor(d / 3600)} h`;
  return new Date(ts * 1000).toLocaleString('pt-BR');
}
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const pct = (a, b) => (b > 0 ? (a / b) * 100 : 0);
const pctTxt = (a, b) => pct(a, b).toLocaleString('pt-BR', { maximumFractionDigits: 1 }) + '%';

const DAYS = 86400;
function rel(ts) {
  if (!ts) return 'sem data';
  const d = Math.floor(Math.max(0, Date.now() / 1000 - ts) / DAYS);
  if (d === 0) return 'hoje';
  if (d === 1) return 'ontem';
  if (d < 60) return `há ${d} dias`;
  if (d < 730) return `há ${Math.floor(d / 30)} meses`;
  return `há ${Math.floor(d / 365)} anos`;
}
const fdate = (ts) => (ts ? new Date(ts * 1000).toLocaleDateString('pt-BR') : '—');
const usedAt = (x) => Math.max(x.mtime || 0, S.accessOk ? x.atime || 0 : 0);
const dateOf = (x) => (S.date.field === 'used' ? usedAt(x) : x.mtime || 0);
const PRESETS = [
  ['any', 'Qualquer data'], ['r7', 'Nos últimos 7 dias'], ['r30', 'Nos últimos 30 dias'], ['r180', 'Nos últimos 6 meses'],
  ['o90', 'Há mais de 3 meses'], ['o180', 'Há mais de 6 meses'], ['o365', 'Há mais de 1 ano'], ['o730', 'Há mais de 2 anos'],
  ['custom', 'Período personalizado…'],
];
function passDate(x) {
  const p = S.date.preset;
  if (p === 'any') return true;
  const t = dateOf(x);
  if (!t) return false;
  const age = Date.now() / 1000 - t;
  if (p[0] === 'r') return age <= +p.slice(1) * DAYS;
  if (p[0] === 'o') return age >= +p.slice(1) * DAYS;
  const from = S.date.from ? new Date(S.date.from + 'T00:00:00').getTime() / 1000 : 0;
  const to = S.date.to ? new Date(S.date.to + 'T23:59:59').getTime() / 1000 : Infinity;
  return t >= from && t <= to;
}
function applyList(list) {
  let l = list.filter(matches).filter(passDate);
  if (S.date.sort === 'oldest') l = [...l].sort((a, b) => (dateOf(a) || 9e12) - (dateOf(b) || 9e12));
  else if (S.date.sort === 'newest') l = [...l].sort((a, b) => dateOf(b) - dateOf(a));
  return l;
}
function whenTxt(x) {
  const t = usedAt(x);
  const old = t && Date.now() / 1000 - t > 365 * DAYS;
  return `<span class="when ${old ? 'old' : ''}" title="Modificado: ${fdate(x.mtime)}${S.accessOk ? ' · Último acesso: ' + fdate(x.atime) : ''}">usado ${rel(t)}</span>`;
}
function dateBar(count, total) {
  const d = S.date;
  return `<div class="datebar">
    ${icon('calendar')}
    <div class="seg small">
      <button class="${d.field === 'used' ? 'on' : ''}" data-df="used" title="${S.accessOk ? 'Último acesso ou modificação, o que for mais recente' : 'Este PC não registra acesso: usa a data de modificação'}">Último uso</button>
      <button class="${d.field === 'modified' ? 'on' : ''}" data-df="modified">Modificação</button>
    </div>
    <select class="sel" id="df-preset">${PRESETS.map(([v, l]) => `<option value="${v}" ${d.preset === v ? 'selected' : ''}>${l}</option>`).join('')}</select>
    ${d.preset === 'custom' ? `<input type="date" class="dinput" id="df-from" value="${d.from}"> <span class="hint">até</span> <input type="date" class="dinput" id="df-to" value="${d.to}">` : ''}
    <select class="sel" id="df-sort">
      <option value="size" ${d.sort === 'size' ? 'selected' : ''}>Maior primeiro</option>
      <option value="oldest" ${d.sort === 'oldest' ? 'selected' : ''}>Sem uso há mais tempo</option>
      <option value="newest" ${d.sort === 'newest' ? 'selected' : ''}>Usado mais recentemente</option>
    </select>
    <span class="grow"></span>
    <span class="hint num">${int(count)}${total != null && total !== count ? ` de ${int(total)}` : ''} ${count === 1 && (total == null || total === 1) ? 'item' : 'itens'}</span>
    <button class="btn sm ${S.multi ? 'on-sel' : ''}" data-multi>${icon('checks')} ${S.multi ? 'Sair da seleção' : 'Selecionar vários'}</button>
  </div>${selBar()}`;
}

// ----- Seleção múltipla -----
function setVisible(list, isDir) {
  S.visible = list.map((x) => ({ path: x.path, name: x.name, size: x.size, isDir: isDir ?? !!x.is_dir, protected: !!x.protected }));
}
function pickCell(x) {
  if (x.protected) return `<div class="pick lock" title="Protegido — não dá pra apagar">${icon('lock')}</div>`;
  return `<div class="pick" data-pick="${esc(x.path)}"><span class="cbox ${S.picked.has(x.path) ? 'on' : ''}"></span></div>`;
}
const pickAttrs = (x) => (S.multi && !x.protected ? ` data-pickpath="${esc(x.path)}"` : '') + (S.picked.has(x.path) ? ' data-picked="1"' : '');
function dedupPicked() {
  const arr = [...S.picked.values()].sort((a, b) => a.path.length - b.path.length);
  const out = [];
  for (const it of arr) {
    const l = it.path.toLowerCase();
    if (!out.some((o) => l.startsWith(o.path.toLowerCase().replace(/\\$/, '') + '\\'))) out.push(it);
  }
  return out;
}
function selBar() {
  if (!S.multi) return '';
  const items = dedupPicked();
  const total = items.reduce((a, i) => a + i.size, 0);
  const selectable = S.visible.filter((v) => !v.protected);
  const nOn = selectable.filter((v) => S.picked.has(v.path)).length;
  const st = nOn === 0 ? '' : nOn === selectable.length ? 'on' : 'mixed';
  return `<div class="selbar">
    <span class="pick" data-pick-all title="Selecionar todos os itens visíveis"><span class="cbox ${st}"></span></span>
    ${S.picked.size
      ? `<span class="selcount"><b class="num">${int(S.picked.size)}</b> ${S.picked.size === 1 ? 'selecionado' : 'selecionados'}</span>
         <span class="seldot">·</span><span class="selsize num">${bytes(total)}</span>
         ${items.length < S.picked.size ? '<span class="hint">(pastas dentro de outras selecionadas contam uma vez só)</span>' : ''}`
      : `<span class="hint">Marque as caixas à esquerda (ou clique na linha) para escolher o que apagar · ${int(selectable.length)} disponíveis</span>`}
    <span class="grow"></span>
    ${S.picked.size ? `<button class="link" data-pick-clear>Limpar seleção</button>` : ''}
    <button class="btn danger" data-bulk-del ${S.picked.size ? '' : 'disabled'}>${icon('trash')} Excluir tudo</button>
  </div>`;
}
function togglePick(path) {
  if (S.picked.has(path)) S.picked.delete(path);
  else {
    const v = S.visible.find((x) => x.path === path);
    if (v && !v.protected) S.picked.set(path, v);
  }
  rerenderKeepScroll();
}
function togglePickAll() {
  const selectable = S.visible.filter((v) => !v.protected);
  const all = selectable.length && selectable.every((v) => S.picked.has(v.path));
  selectable.forEach((v) => (all ? S.picked.delete(v.path) : S.picked.set(v.path, v)));
  rerenderKeepScroll();
}

// ---------------------------------------------------------------------------
// Paletas de cores
// ---------------------------------------------------------------------------
const PALETTES = {
  caramelo: {
    name: 'Caramelo', desc: 'Marrom, bege e laranja (padrão)',
    acc: '#ff8a3d', deep: '#ff6a1f', acc2: '#ffb65c', hi: '#ffc27a', soft: '#ffaa64', caramel: '#9a6440',
    text: '#f6eadb', beige: '#f3e6d4', sand: '#d9bf9f', cream: '#fff6ea', tint: '#ffe6c8', onAcc: '#2a1408',
    panel: ['#462a1a', '#24150d'], brown: ['#5a3622', '#3a2316'], bg: ['#4a2a17', '#3b2012', '#1d110a', '#0f0805', '#120a06'],
    blobs: ['#ff7a2f', '#b86a3a', '#ffb65c', '#e8c7a0'],
    series: ['#ff7a2f', '#ffb65c', '#f0d2ad', '#c98b5e', '#e05a2a', '#9c5d36', '#d8b48c', '#a8805f', '#ffd29a', '#7a5038'],
  },
  cafe: {
    name: 'Café com leite', desc: 'Tons de café, mais calmo e menos laranja',
    acc: '#d9925a', deep: '#b8703c', acc2: '#e8c49a', hi: '#f2d6b3', soft: '#d9a878', caramel: '#8c6446',
    text: '#f1e7dc', beige: '#ede0d0', sand: '#cbb59b', cream: '#fbf4ec', tint: '#eedccb', onAcc: '#2b1a0e',
    panel: ['#3e2c21', '#1f1610'], brown: ['#4e3829', '#33251b'], bg: ['#3a2a1f', '#2c2018', '#17110c', '#0c0906', '#0f0b08'],
    blobs: ['#c98a55', '#7d5a40', '#e8c49a', '#f2e2cf'],
    series: ['#d9925a', '#e8c49a', '#f2e2cf', '#a8774f', '#b8703c', '#7d5a40', '#cbb59b', '#9b8670', '#f2d6b3', '#5e4535'],
  },
  sol: {
    name: 'Pôr do sol', desc: 'Coral, pêssego e ameixa',
    acc: '#ff6f61', deep: '#e8485a', acc2: '#ffb38a', hi: '#ffcfa8', soft: '#ff9a85', caramel: '#a85a6a',
    text: '#f9e9e6', beige: '#f5e1dc', sand: '#ddb9b2', cream: '#fff5f2', tint: '#ffdcd4', onAcc: '#2d0f14',
    panel: ['#46222c', '#22111a'], brown: ['#5a2a38', '#3b1a26'], bg: ['#4a1f33', '#3a1729', '#1d0c16', '#0e060b', '#12070d'],
    blobs: ['#ff6f61', '#a8466e', '#ffb38a', '#f2b8c6'],
    series: ['#ff6f61', '#ffb38a', '#f2b8c6', '#d77a8f', '#e8485a', '#a8466e', '#ffcfa8', '#b98b9a', '#ff9a85', '#7d3550'],
  },
  floresta: {
    name: 'Floresta', desc: 'Verde musgo e folhas',
    acc: '#6fcf7c', deep: '#3fae5a', acc2: '#c5e48a', hi: '#d8f0b0', soft: '#95d99a', caramel: '#5f8a5a',
    text: '#e9f2e6', beige: '#e2ecdc', sand: '#b9cbb2', cream: '#f5fbf2', tint: '#d6ecd0', onAcc: '#0e2412',
    panel: ['#22382a', '#111e16'], brown: ['#2c4a35', '#1d3326'], bg: ['#1f3a28', '#183020', '#0c1a11', '#060d08', '#08110b'],
    blobs: ['#4fbf6a', '#3a7a4f', '#c5e48a', '#b7d8c0'],
    series: ['#6fcf7c', '#c5e48a', '#b7d8c0', '#5f8a5a', '#3fae5a', '#2f6b45', '#d8f0b0', '#8aa98a', '#95d99a', '#3d5c42'],
  },
  oceano: {
    name: 'Oceano', desc: 'Azul profundo e água-marinha',
    acc: '#4fb3ff', deep: '#2a8cff', acc2: '#7fe3e0', hi: '#b5ecff', soft: '#7cc6ff', caramel: '#4f7fa8',
    text: '#e6f0fa', beige: '#dde9f5', sand: '#adc2d6', cream: '#f3f9ff', tint: '#d2e6fa', onAcc: '#06192e',
    panel: ['#1d3048', '#0f1a29'], brown: ['#24405f', '#182c44'], bg: ['#163152', '#112640', '#08131f', '#04090f', '#060c14'],
    blobs: ['#2a8cff', '#2b6a8f', '#7fe3e0', '#b5d4f0'],
    series: ['#4fb3ff', '#7fe3e0', '#b5d4f0', '#4f7fa8', '#2a8cff', '#2b6a8f', '#b5ecff', '#8aa3bb', '#7cc6ff', '#34506e'],
  },
  lavanda: {
    name: 'Lavanda', desc: 'Lilás, rosa e noite',
    acc: '#a78bfa', deep: '#8b5cf6', acc2: '#f0abfc', hi: '#ddd0ff', soft: '#c4b0ff', caramel: '#7d6aa8',
    text: '#efeafa', beige: '#e8e1f5', sand: '#bfb3d6', cream: '#f8f5ff', tint: '#e2d8fa', onAcc: '#1a0f33',
    panel: ['#30254a', '#181226'], brown: ['#3d2f5c', '#2a2042'], bg: ['#2e2152', '#241a42', '#110c21', '#080611', '#0b0816'],
    blobs: ['#8b5cf6', '#7a4a9e', '#f0abfc', '#c9b8f0'],
    series: ['#a78bfa', '#f0abfc', '#c9b8f0', '#7d6aa8', '#8b5cf6', '#7a4a9e', '#ddd0ff', '#a39bb8', '#c4b0ff', '#4e3d75'],
  },
  cereja: {
    name: 'Cereja', desc: 'Vermelho vinho e rosa',
    acc: '#ff4d6d', deep: '#e0294f', acc2: '#ff8fa3', hi: '#ffc2cd', soft: '#ff7a92', caramel: '#a8455a',
    text: '#fbe8ec', beige: '#f5dfe4', sand: '#d9b0ba', cream: '#fff4f6', tint: '#ffd6de', onAcc: '#2e0610',
    panel: ['#45192a', '#220c15'], brown: ['#5c2034', '#3d1424'], bg: ['#4d1427', '#3b0f1f', '#1d0710', '#0e0308', '#12040a'],
    blobs: ['#ff4d6d', '#9e2848', '#ff8fa3', '#f2bcc8'],
    series: ['#ff4d6d', '#ff8fa3', '#f2bcc8', '#a8455a', '#e0294f', '#9e2848', '#ffc2cd', '#b88a95', '#ff7a92', '#6b1c33'],
  },
  grafite: {
    name: 'Grafite', desc: 'Cinza neutro com brilho branco',
    acc: '#d4d4d8', deep: '#a1a1aa', acc2: '#fafafa', hi: '#ffffff', soft: '#e4e4e7', caramel: '#71717a',
    text: '#f4f4f5', beige: '#e4e4e7', sand: '#b4b4bb', cream: '#ffffff', tint: '#e8e8ec', onAcc: '#111113',
    panel: ['#2c2c31', '#161619'], brown: ['#3a3a40', '#27272b'], bg: ['#2a2a30', '#202025', '#0f0f12', '#070708', '#0a0a0c'],
    blobs: ['#9a9aa3', '#55555c', '#d4d4d8', '#b4b4bb'],
    series: ['#f4f4f5', '#d4d4d8', '#a1a1aa', '#e4e4e7', '#71717a', '#52525b', '#b4b4bb', '#8a8a93', '#ffffff', '#3f3f46'],
  },
};
const hexRgb = (h) => { const n = parseInt(h.slice(1), 16); return `${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}`; };
const SETTINGS_KEY = 'garimpo.settings';
let SETTINGS = { palette: 'caramelo', blobs: true, blur: true };
try { SETTINGS = { ...SETTINGS, ...JSON.parse(localStorage.getItem(SETTINGS_KEY) || '{}') }; } catch (e) {}
function saveSettings() { try { localStorage.setItem(SETTINGS_KEY, JSON.stringify(SETTINGS)); } catch (e) {} }
let PAL = PALETTES.caramelo;
function applyPalette(id) {
  PAL = PALETTES[id] || PALETTES.caramelo;
  const st = document.documentElement.style;
  const set = (k, v) => st.setProperty(k, v);
  const p = PAL;
  set('--orange', p.acc); set('--orange-2', p.deep); set('--amber', p.acc2); set('--hi', p.hi); set('--caramel', p.caramel);
  set('--text-rgb', hexRgb(p.text)); set('--beige', p.beige); set('--sand', p.sand); set('--cream', p.cream); set('--on-acc', p.onAcc);
  set('--acc', hexRgb(p.acc)); set('--acc-deep', hexRgb(p.deep)); set('--acc2', hexRgb(p.acc2)); set('--acc-soft', hexRgb(p.soft)); set('--tint', hexRgb(p.tint));
  set('--panel-a', hexRgb(p.panel[0])); set('--panel-b', hexRgb(p.panel[1])); set('--brown-1', p.brown[0]); set('--brown-2', p.brown[1]);
  ['--bg-a', '--bg-b', '--bg-c', '--bg-d', '--espresso'].forEach((k, i) => set(k, p.bg[i]));
  p.blobs.forEach((c, i) => set(`--blob${i + 1}`, c));
  Object.keys(CAT_COLORS).forEach((k, i) => (CAT_COLORS[k] = p.series[i % p.series.length]));
  WARM.splice(0, WARM.length, ...p.series);
}
function applyEffects() {
  document.body.classList.toggle('no-blobs', !SETTINGS.blobs);
  document.body.classList.toggle('no-blur', !SETTINGS.blur);
}

const CAT_COLORS = {
  'Vídeos': '#ff7a2f',
  'Imagens': '#ffb65c',
  'Áudio': '#f0d2ad',
  'Documentos': '#c98b5e',
  'Compactados': '#e05a2a',
  'Programas & jogos': '#9c5d36',
  'Desenvolvimento': '#d8b48c',
  'Outros': '#a8805f',
};
const WARM = ['#ff8a3d', '#ffb65c', '#c98b5e', '#f0d2ad', '#e05a2a', '#9c5d36', '#ffd29a', '#b8754a', '#7a5038', '#ffa36b'];

// ---------------------------------------------------------------------------
// Estado
// ---------------------------------------------------------------------------
const S = {
  view: 'dashboard',
  summary: null,
  drives: [],
  selected: new Set(),
  scanning: false,
  progress: null,
  explore: { path: '', listing: null, loading: false, error: null },
  heavyMode: 'all',
  filter: '',
  accessOk: true,
  date: { field: 'used', preset: 'any', from: '', to: '', sort: 'size' },
  junk: { loading: false, data: null, sel: new Set() },
  games: { loading: false, data: null, sel: new Set(), filter: 'all', sort: 'size' },
  expanded: new Set(),
  multi: false,
  picked: new Map(),
  visible: [],
  toTrash: false,
  lastClick: { x: innerWidth / 2, y: innerHeight / 2 },
};

const FUN = [
  'Peneirando pastas…', 'Cavando fundo no AppData…', 'Pesando cada arquivo…', 'Procurando pepitas de gigabytes…',
  'Desenterrando caches esquecidos…', 'Medindo o tamanho da bagunça…', 'Seguindo o rastro dos downloads…',
  'Espiando atrás dos jogos instalados…', 'Contando bytes com carinho…',
];

const VIEWS = {
  dashboard: { title: 'Painel', sub: 'Uma visão geral de onde mora o peso do seu PC', render: renderDashboard },
  quick: { title: 'Limpeza rápida', sub: 'Lixo que dá pra apagar sem se preocupar — você só confirma', render: renderQuick },
  games: { title: 'Jogos', sub: 'O que está instalado, há quanto tempo você não joga e o que dá pra desinstalar', render: renderGames },
  settings: { title: 'Configurações', sub: 'Deixe o Garimpo com a sua cara', render: renderSettings },
  heavy: { title: 'Pastas pesadas', sub: 'Onde o espaço realmente se acumula', render: renderHeavy },
  files: { title: 'Arquivos grandes', sub: 'Os maiores arquivos encontrados na varredura', render: renderFiles },
  explore: { title: 'Explorar', sub: 'Navegue pelas pastas e veja o que pesa em cada uma', render: renderExplore },
  clean: { title: 'Faxina sugerida', sub: 'Caches, temporários e builds que costumam ser seguros de limpar', render: renderClean },
};

const $ = (s) => document.querySelector(s);
const viewEl = $('#view');

// ---------------------------------------------------------------------------
// Navegação e renderização
// ---------------------------------------------------------------------------
function setView(v) {
  if (v !== S.view) S.picked.clear();
  S.view = v;
  document.querySelectorAll('.nav-item').forEach((b) => b.classList.toggle('active', b.dataset.view === v));
  $('#view-title').textContent = VIEWS[v].title;
  $('#view-sub').textContent = VIEWS[v].sub;
  render();
  viewEl.scrollTop = 0;
}

function render() {
  viewEl.innerHTML = VIEWS[S.view].render();
  afterRender();
}

function afterRender() {
  if (S.view === 'dashboard') bindDonut();
  updateProgressDom();
}

const matches = (item) => {
  if (!S.filter) return true;
  const f = S.filter.toLowerCase();
  return (item.name || '').toLowerCase().includes(f) || (item.path || '').toLowerCase().includes(f);
};

function needData() {
  if (S.scanning) return `<div class="glass card fade-in">${scanLiveInner()}</div>`;
  return `<div class="glass card empty fade-in">
    <div class="orb idle"><div class="ring"></div><div class="ring r2"></div><svg class="core" viewBox="0 0 48 48">${logoInner()}</svg></div>
    <h2>Ainda não garimpamos nada</h2>
    <p>Clique em <b>Vasculhar</b> para descobrir quais pastas e arquivos estão comendo o espaço do seu PC.</p>
    <button class="btn primary" data-act="scan">${icon('radar')} Começar a garimpar</button>
  </div>`;
}
const logoInner = () => `<defs><linearGradient id="lg2" x1="0" y1="0" x2="1" y2="1"><stop offset="0" style="stop-color:var(--hi)"/><stop offset="1" style="stop-color:var(--orange-2)"/></linearGradient></defs><circle cx="20" cy="20" r="12" fill="none" style="stroke:var(--beige)" stroke-width="4"/><path d="M29 29l9 9" style="stroke:var(--beige)" stroke-width="5" stroke-linecap="round"/><path d="M14 22l3-7 6-2 5 4v5l-5 4h-6z" fill="url(#lg2)"/>`;

// ----- Painel -----
function renderDashboard() {
  const s = S.summary;
  const has = s && s.has_data;
  let h = '<div class="grid dash fade-in">';

  if (S.scanning) h += `<div class="glass card span-12">${scanLiveInner()}</div>`;
  else if (!has) h += `<div class="span-12">${needData()}</div>`;
  else h += heroCard(s);

  h += `<div class="glass card spot span-12">
      <div class="card-h"><h3>${icon('drive')} Seus discos</h3><span class="hint">${S.drives.length} encontrado(s)</span></div>
      <div class="drives">${S.drives.map(driveCard).join('') || '<div class="hint">Carregando…</div>'}</div>
    </div>`;

  if (has) {
    h += donutCard(s);
    h += topFoldersCard(s);
    h += topFilesCard(s);
    h += cleanCard(s);
  }
  return h + '</div>';
}

function heroCard(s) {
  const [n, u] = bytesParts(s.total_bytes);
  return `<div class="glass card hero spot span-12">
    <div style="position:relative;z-index:1">
      <div class="kicker">${s.cancelled ? 'Varredura parcial' : 'Garimpo concluído'} · ${ago(s.finished_at)}</div>
      <div class="big-num num">${n}<small>${u}</small></div>
      <div class="hero-sub">analisados em ${dur(s.duration_ms)}. A maior pasta de verdade é
        <b>${esc(s.heavy[0]?.name || '—')}</b>${s.heavy[0] ? ` com ${bytes(s.heavy[0].size)}` : ''}.</div>
      ${s.cancelled ? `<div class="banner" style="margin-top:14px">${icon('alert')} Você parou a varredura no meio — os números estão incompletos.</div>` : ''}
    </div>
    <div class="stat-row">
      <div class="stat"><div class="stat-v num">${int(s.total_files)}</div><div class="stat-l">arquivos</div></div>
      <div class="stat"><div class="stat-v num">${int(s.total_dirs)}</div><div class="stat-l">pastas</div></div>
      <div class="stat"><div class="stat-v num">${dur(s.duration_ms)}</div><div class="stat-l">tempo de varredura</div></div>
      <div class="stat"><div class="stat-v num">${int(s.denied)}</div><div class="stat-l">pastas sem permissão</div></div>
    </div>
  </div>`;
}

function scanLiveInner() {
  return `<div class="scan-live">
    <div class="orb"><div class="ring"></div><div class="ring r2"></div><svg class="core" viewBox="0 0 48 48">${logoInner()}</svg></div>
    <div style="min-width:0">
      <div class="kicker">Vasculhando</div>
      <h2>Garimpando o seu PC</h2>
      <div class="scan-msg" id="sl-msg">${FUN[0]}</div>
      <div class="scan-stats">
        <div class="stat"><div class="stat-v num" id="sl-bytes">0 B</div><div class="stat-l">encontrados</div></div>
        <div class="stat"><div class="stat-v num" id="sl-files">0</div><div class="stat-l">arquivos</div></div>
        <div class="stat"><div class="stat-v num" id="sl-dirs">0</div><div class="stat-l">pastas</div></div>
        <div class="stat"><div class="stat-v num" id="sl-speed">—</div><div class="stat-l">arquivos/s</div></div>
      </div>
      <div class="scan-path" id="sl-path">Preparando…</div>
    </div>
  </div>`;
}

function ringSvg(p, size = 70, stroke = 7) {
  const r = (size - stroke) / 2, c = 2 * Math.PI * r;
  const col = p > 90 ? '#ff5d4a' : p > 75 ? PAL.acc : PAL.acc2;
  return `<svg viewBox="0 0 ${size} ${size}">
    <circle cx="${size / 2}" cy="${size / 2}" r="${r}" fill="none" style="stroke:rgba(var(--tint),.1)" stroke-width="${stroke}"/>
    <circle cx="${size / 2}" cy="${size / 2}" r="${r}" fill="none" stroke="${col}" stroke-width="${stroke}" stroke-linecap="round"
      stroke-dasharray="${(c * p) / 100} ${c}" style="filter:drop-shadow(0 0 6px ${col})"/></svg>`;
}
function driveCard(d) {
  const used = d.total - d.free, p = pct(used, d.total);
  return `<div class="drive-card">
    <div class="ring-g">${ringSvg(p)}<div class="pct num">${Math.round(p)}%</div></div>
    <div style="min-width:0"><div class="t">${esc(d.letter)}: <span style="font-weight:400;color:var(--text-2)">${esc(d.label)}</span></div>
      <div class="s"><b style="color:var(--beige)">${bytes(d.free)}</b> livres<br>${bytes(used)} usados de ${bytes(d.total)}</div></div>
  </div>`;
}

function donutCard(s) {
  const cats = s.categories.filter((c) => c.bytes > 0).sort((a, b) => b.bytes - a.bytes);
  const total = cats.reduce((a, c) => a + c.bytes, 0) || 1;
  const R = 80, C = 2 * Math.PI * R, GAP = cats.length > 1 ? 3 : 0;
  let off = 0;
  const segs = cats.map((c, i) => {
    const len = Math.max(0, (c.bytes / total) * C - GAP);
    const seg = `<circle class="seg" data-i="${i}" cx="105" cy="105" r="${R}" fill="none" stroke="${CAT_COLORS[c.name]}" stroke-width="24"
      stroke-dasharray="${len} ${C - len}" stroke-dashoffset="${-off}" style="filter:drop-shadow(0 0 6px ${CAT_COLORS[c.name]}66)"/>`;
    off += (c.bytes / total) * C;
    return seg;
  }).join('');
  const [n, u] = bytesParts(total);
  return `<div class="glass card spot span-5">
    <div class="card-h"><h3>${icon('pie')} Do que é feito o seu disco</h3></div>
    <div class="donut-wrap">
      <div class="donut" id="donut"><svg viewBox="0 0 210 210">${segs}</svg>
        <div class="center"><b class="num" id="donut-v">${n} ${u}</b><span id="donut-l">em arquivos</span></div></div>
      <div class="legend">${cats.map((c, i) => `<div class="legend-row" data-i="${i}">
        <span class="sw" style="background:${CAT_COLORS[c.name]};box-shadow:0 0 8px ${CAT_COLORS[c.name]}88"></span>
        <span class="ln">${c.name}</span><span class="lv num">${bytes(c.bytes)} <span class="lp">${pctTxt(c.bytes, total)}</span></span></div>`).join('')}</div>
    </div>
  </div>`;
}
function bindDonut() {
  const s = S.summary;
  if (!s || !s.has_data || !$('#donut')) return;
  const cats = s.categories.filter((c) => c.bytes > 0).sort((a, b) => b.bytes - a.bytes);
  const total = cats.reduce((a, c) => a + c.bytes, 0);
  const segs = [...document.querySelectorAll('#donut .seg')];
  const rows = [...document.querySelectorAll('.legend-row')];
  const hl = (i) => {
    segs.forEach((el, j) => (el.style.opacity = i == null || i === j ? 1 : 0.25));
    rows.forEach((el, j) => el.classList.toggle('hl', i === j));
    if (i == null) { $('#donut-v').textContent = bytes(total); $('#donut-l').textContent = 'em arquivos'; }
    else { $('#donut-v').textContent = bytes(cats[i].bytes); $('#donut-l').textContent = `${cats[i].name} · ${int(cats[i].count)} arquivos`; }
  };
  [...segs, ...rows].forEach((el) => {
    el.addEventListener('mouseenter', () => hl(+el.dataset.i));
    el.addEventListener('mouseleave', () => hl(null));
  });
}

function topFoldersCard(s) {
  const list = s.heavy.slice(0, 6);
  const max = list[0]?.size || 1;
  return `<div class="glass card spot span-7">
    <div class="card-h"><h3>${icon('folder')} Os maiores vilões</h3><button class="link" data-go="heavy">Ver todas →</button></div>
    <div class="list">${list.map((f, i) => folderRow(f, i, max, true)).join('') || '<div class="nothing">Nada acima de 100 MB.</div>'}</div>
  </div>`;
}
function topFilesCard(s) {
  const list = s.files.slice(0, 5);
  const max = list[0]?.size || 1;
  return `<div class="glass card spot span-7">
    <div class="card-h"><h3>${icon('file')} Arquivos gigantes</h3><button class="link" data-go="files">Ver todos →</button></div>
    <div class="list">${list.map((f, i) => fileRow(f, i, max, true)).join('') || '<div class="nothing">Nenhum arquivo grande.</div>'}</div>
  </div>`;
}
function cleanCard(s) {
  const ok = s.suggestions.filter((x) => !x.protected);
  const total = ok.reduce((a, x) => a + x.size, 0);
  return `<div class="glass card spot span-5">
    <div class="card-h"><h3>${icon('broom')} Faxina possível</h3><button class="link" data-go="quick">${icon('bolt')} Limpeza rápida →</button></div>
    <div class="savings num">${bytes(total)}</div>
    <div class="hint" style="margin-bottom:14px">em caches, temporários e builds que dá pra recriar</div>
    <div class="list">${ok.slice(0, 4).map((f) => `<div class="row compact clickable" data-explore="${esc(f.path)}" style="grid-template-columns:40px minmax(0,1fr) auto">
      <div class="ficon">${icon('broom')}</div>
      <div class="meta"><div class="n">${esc(f.name)}</div><div class="p"><bdi>${esc(f.tag || '')}</bdi></div></div>
      <div class="size num">${bytes(f.size)}</div></div>`).join('') || '<div class="nothing">Tudo limpinho por aqui ✨</div>'}</div>
  </div>`;
}

// ----- Configurações -----
function renderSettings() {
  const sw = (id, p) => `<button class="pal ${SETTINGS.palette === id ? 'on' : ''}" data-palette="${id}">
    <div class="pal-prev" style="background: radial-gradient(120px 90px at 85% 0%, ${p.blobs[0]}88, transparent 70%), radial-gradient(120px 90px at 0% 100%, ${p.blobs[1]}77, transparent 70%), linear-gradient(160deg, ${p.bg[0]}, ${p.bg[3]})">
      <div class="pal-card" style="border-color:${p.tint}33;background:${p.tint}14">
        <i style="background:linear-gradient(135deg, ${p.hi}, ${p.acc} 55%, ${p.deep});box-shadow:0 0 14px ${p.acc}aa"></i>
        <span style="background:${p.text}cc"></span><span style="background:${p.text}55;width:60%"></span>
        <div class="pal-dots">${p.series.slice(0, 5).map((c) => `<b style="background:${c}"></b>`).join('')}</div>
      </div>
    </div>
    <div class="pal-name">${esc(p.name)}${SETTINGS.palette === id ? ` <span class="pal-on">${icon('checks')} em uso</span>` : ''}</div>
    <div class="pal-desc">${esc(p.desc)}</div>
  </button>`;
  return `<div class="fade-in">
    <div class="glass card spot" style="margin-bottom:18px">
      <div class="card-h"><h3>${icon('palette')} Paleta de cores</h3><span class="hint">Muda na hora e fica salva</span></div>
      <div class="palettes">${Object.entries(PALETTES).map(([id, p]) => sw(id, p)).join('')}</div>
    </div>
    <div class="glass card spot">
      <div class="card-h"><h3>${icon('sparkle')} Efeitos</h3><span class="hint">Desligue se o PC estiver lento</span></div>
      <div class="fx-list">
        <label class="fx"><div><b>Luzes animadas no fundo</b><span>As manchas de luz que passam por trás do vidro.</span></div>
          <span class="switch"><input type="checkbox" data-fx="blobs" ${SETTINGS.blobs ? 'checked' : ''}><span class="tr"></span></span></label>
        <label class="fx"><div><b>Vidro fosco (desfoque)</b><span>O efeito de vidro estilo Apple nos painéis. Pesa um pouco mais na placa de vídeo.</span></div>
          <span class="switch"><input type="checkbox" data-fx="blur" ${SETTINGS.blur ? 'checked' : ''}><span class="tr"></span></span></label>
      </div>
    </div>
  </div>`;
}

// ----- Linhas -----
function actions({ path, name, size, isDir, protectedItem, canExplore = true }) {
  const a = (act, ic, tip, cls = '', dis = false) =>
    `<button class="ibtn ${cls}" data-act="${act}" data-path="${esc(path)}" data-name="${esc(name)}" data-size="${size}" data-dir="${isDir ? 1 : 0}" data-tip="${tip}" ${dis ? 'disabled' : ''}>${icon(ic)}</button>`;
  return `<div class="acts">
    ${canExplore && isDir ? a('explore', 'enter', 'Ver conteúdo') : ''}
    ${a('ctx', 'scan', 'Analisar o que é')}
    ${a('open', 'external', isDir ? 'Abrir no Explorador' : 'Mostrar no Explorador')}
    ${a('del', protectedItem ? 'lock' : 'trash', protectedItem ? 'Protegida pelo sistema' : 'Remover', 'del', protectedItem)}
  </div>`;
}
function rankBadge(i) {
  return `<div class="rank ${i < 3 ? 'g' + (i + 1) : ''} num">${i + 1}</div>`;
}
function folderRow(f, i, max, compact = false) {
  const tag = f.tag ? `<span class="tag">${esc(f.tag.split(' — ')[0])}</span>` : '';
  const lock = f.protected ? `<span class="tag lock">sistema</span>` : '';
  const sub = `${whenTxt(f)} · ${f.top_child ? `maior: ${esc(f.top_child)}` : `${int(f.files)} arquivos`}`;
  if (compact) {
    return `<div class="row compact clickable" data-explore="${esc(f.path)}">
      <div class="ficon">${icon('folder')}</div>
      <div class="meta"><div class="n">${esc(f.name)} ${tag}${lock}</div><div class="p"><bdi>${esc(f.path)}</bdi></div></div>
      <div><div class="bar"><i style="width:${pct(f.size, max)}%"></i></div></div>
      <div class="size num">${bytes(f.size)}</div>
      ${actions({ path: f.path, name: f.name, size: f.size, isDir: true, protectedItem: f.protected })}
    </div>`;
  }
  return `<div class="row clickable" data-explore="${esc(f.path)}"${pickAttrs(f)}>
    ${S.multi ? pickCell(f) : rankBadge(i)}
    <div class="ficon">${icon(f.tag ? 'broom' : 'folder')}</div>
    <div class="meta"><div class="n">${esc(f.name)} ${tag}${lock}</div><div class="p"><bdi>${esc(f.path)}</bdi></div></div>
    <div><div class="bar"><i style="width:${pct(f.size, max)}%"></i></div><div class="bar-l">${sub}</div></div>
    <div class="size num">${bytes(f.size)}<small>${int(f.dirs)} subpastas</small></div>
    ${actions({ path: f.path, name: f.name, size: f.size, isDir: true, protectedItem: f.protected })}
  </div>`;
}
function fileRow(f, i, max, compact = false) {
  const col = CAT_COLORS[f.category] || '#d9bf9f';
  const ic = `<div class="ficon file" style="color:${col}">${icon('file')}</div>`;
  const tag = `<span class="tag cat">${esc(f.category)}</span>`;
  const act = actions({ path: f.path, name: f.name, size: f.size, isDir: false, protectedItem: f.protected });
  if (compact) {
    return `<div class="row compact clickable" data-explore="${esc(f.parent)}">
      ${ic}<div class="meta"><div class="n">${esc(f.name)}</div><div class="p"><bdi>${esc(f.parent)}</bdi></div></div>
      <div><div class="bar"><i style="width:${pct(f.size, max)}%"></i></div></div>
      <div class="size num">${bytes(f.size)}</div>${act}</div>`;
  }
  return `<div class="row clickable" data-explore="${esc(f.parent)}"${pickAttrs(f)}>
    ${S.multi ? pickCell(f) : rankBadge(i)}${ic}
    <div class="meta"><div class="n">${esc(f.name)} ${tag}</div><div class="p"><bdi>${esc(f.parent)}</bdi></div></div>
    <div><div class="bar"><i style="width:${pct(f.size, max)}%"></i></div><div class="bar-l">${whenTxt(f)}</div></div>
    <div class="size num">${bytes(f.size)}</div>${act}</div>`;
}

// ----- Pastas pesadas -----
function renderHeavy() {
  const s = S.summary;
  if (!s || !s.has_data) return needData();
  let list = s.heavy;
  if (S.heavyMode === 'specific') {
    const paths = list.map((x) => x.path.toLowerCase() + '\\');
    list = list.filter((x) => { const me = x.path.toLowerCase() + '\\'; return !paths.some((p) => p !== me && p.startsWith(me)); });
  }
  const all = list.length;
  list = applyList(list);
  setVisible(list, true);
  const max = Math.max(1, ...list.map((x) => x.size));
  return `<div class="fade-in">
    ${dateBar(list.length, all)}
    <div class="toolbar">
      <div class="seg">
        <button class="${S.heavyMode === 'all' ? 'on' : ''}" data-heavy="all">Todas</button>
        <button class="${S.heavyMode === 'specific' ? 'on' : ''}" data-heavy="specific">Só as mais específicas</button>
      </div>
      <div class="hint">${list.length} pastas acima de 100 MB onde o peso não vem de uma única subpasta</div>
    </div>
    <div class="list">${list.map((f, i) => folderRow(f, i, max)).join('') || '<div class="nothing">Nada encontrado.</div>'}</div>
  </div>`;
}

// ----- Arquivos -----
function renderFiles() {
  const s = S.summary;
  if (!s || !s.has_data) return needData();
  const list = applyList(s.files);
  setVisible(list, false);
  const max = Math.max(1, ...list.map((x) => x.size));
  return `<div class="fade-in">
    ${dateBar(list.length, s.files.length)}
    <div class="toolbar"><div class="hint">Os ${int(list.length)} maiores arquivos (a partir de 16 MB). Clique para ver a pasta onde está.</div></div>
    <div class="list">${list.map((f, i) => fileRow(f, i, max)).join('') || '<div class="nothing">Nada encontrado.</div>'}</div>
  </div>`;
}

// ----- Faxina -----
function renderClean() {
  const s = S.summary;
  if (!s || !s.has_data) return needData();
  const list = applyList(s.suggestions);
  setVisible(list, true);
  const total = list.filter((x) => !x.protected).reduce((a, x) => a + x.size, 0);
  const max = Math.max(1, ...list.map((x) => x.size));
  return `<div class="fade-in">
    ${dateBar(list.length, s.suggestions.length)}
    <div class="glass card spot" style="margin-bottom:16px;display:flex;align-items:center;gap:24px">
      <div><div class="kicker">Dá pra liberar até</div><div class="savings num">${bytes(total)}</div></div>
      <div class="hint" style="line-height:1.6">Estas pastas costumam ser recriadas automaticamente pelos programas (caches, temporários,
        <code>node_modules</code>, builds). Mesmo assim, <b style="color:var(--beige)">confira antes</b> — por padrão tudo vai para a Lixeira, então dá pra desfazer.</div>
    </div>
    <div class="list">${list.map((f, i) => folderRow(f, i, max)).join('') || '<div class="nothing">Nenhuma sugestão acima de 50 MB.</div>'}</div>
  </div>`;
}

// ----- Explorar -----
function renderExplore() {
  const e = S.explore;
  if (!e.listing && !e.loading && !e.error) { loadExplore(e.path); }
  if (e.loading && !e.listing) return `<div class="loading"><div class="spinner"></div> Medindo pastas…</div>`;
  if (e.error) return `<div class="glass card fade-in"><div class="banner">${icon('alert')} ${esc(e.error)}</div>
      <button class="btn" data-nav="${esc(e.lastGood ?? '')}">${icon('up')} Voltar</button></div>`;
  const L = e.listing;
  const crumbs = buildCrumbs(L.path);
  const entries = applyList(L.entries);
  setVisible(L.path ? entries : [], null);
  const max = Math.max(1, ...entries.map((x) => x.size));
  const top = L.entries.filter((x) => x.size > 0).slice(0, 10);
  const totalTop = L.size || 1;
  const rest = Math.max(0, L.size - top.reduce((a, x) => a + x.size, 0));
  const compo = top.map((x, i) => `<i style="flex:${x.size};background:${WARM[i % WARM.length]}" title="${esc(x.name)} · ${bytes(x.size)}" data-nav="${x.is_dir ? esc(x.path) : ''}"></i>`).join('')
    + (rest > 0 ? `<i style="flex:${rest};background:rgba(255,230,200,.12)" title="Outros · ${bytes(rest)}"></i>` : '');

  return `<div class="fade-in">
    <div class="crumbs">${crumbs}</div>
    <div class="explore-head">
      <div><h2>${icon(L.path ? 'folder' : 'drive')} ${esc(L.name)} ${L.protected && L.path ? '<span class="tag lock">sistema</span>' : ''}</h2>
        <div class="sub num">${bytes(L.size)} · ${int(L.files)} arquivos · ${int(L.dirs)} pastas</div></div>
      <div style="display:flex;gap:8px">
        ${L.parent != null ? `<button class="btn" data-nav="${esc(L.parent)}">${icon('up')} Subir</button>` : ''}
        ${L.path ? `<button class="btn" data-act="open" data-path="${esc(L.path)}" data-dir="1">${icon('external')} Abrir no Explorador</button>` : ''}
      </div>
    </div>
    ${!L.from_scan && L.path ? `<div class="banner">${icon('info')} Esta pasta não estava na última varredura — os tamanhos foram calculados agora.</div>` : ''}
    ${top.length ? `<div class="compo">${compo}</div>
      <div class="compo-leg">${top.slice(0, 6).map((x, i) => `<span><b style="background:${WARM[i % WARM.length]}"></b>${esc(x.name)} ${pctTxt(x.size, totalTop)}</span>`).join('')}</div>` : ''}
    ${L.path ? dateBar(entries.length, L.entries.length) : ''}
    <div class="list">${entries.map((x) => exploreRow(x, max, L.size)).join('') || '<div class="nothing">Pasta vazia (ou nada bate com o filtro).</div>'}</div>
    ${L.hidden_files ? `<div class="hint" style="padding:14px 4px">+ ${int(L.hidden_files)} arquivos menores (${bytes(L.hidden_bytes)}) não mostrados.</div>` : ''}
  </div>`;
}
function exploreRow(x, max, total) {
  const ic = x.is_dir
    ? `<div class="ficon">${icon(x.path.length <= 3 ? 'drive' : 'folder')}</div>`
    : `<div class="ficon file" style="color:${CAT_COLORS[x.category] || '#d9bf9f'}">${icon('file')}</div>`;
  const sub = (x.is_dir ? (x.denied ? 'sem permissão' : `${int(x.files)} arquivos · ${int(x.dirs)} pastas`) : esc(x.category || '')) + (x.mtime ? ' · ' + whenTxt(x) : '');
  const multi = S.multi && x.path.length > 3;
  return `<div class="row compact ${multi ? 'pickrow' : ''} ${x.is_dir || multi ? 'clickable' : ''}" ${x.is_dir ? `data-nav="${esc(x.path)}"` : ''}${multi ? pickAttrs(x) : ''}>
    ${multi ? pickCell(x) : ''}${ic}
    <div class="meta"><div class="n">${esc(x.name)} ${x.protected && x.path.length > 3 ? '<span class="tag lock">sistema</span>' : ''}</div><div class="p" style="direction:ltr">${sub}</div></div>
    <div><div class="bar"><i style="width:${pct(x.size, max)}%"></i></div><div class="bar-l num">${pctTxt(x.size, total)} desta pasta</div></div>
    <div class="size num">${bytes(x.size)}</div>
    ${actions({ path: x.path, name: x.name, size: x.size, isDir: x.is_dir, protectedItem: x.protected, canExplore: multi })}
  </div>`;
}
function buildCrumbs(path) {
  const out = [`<button class="crumb ${path ? '' : 'last'}" data-nav="">Este computador</button>`];
  if (path) {
    const parts = path.split('\\').filter(Boolean);
    let acc = '';
    parts.forEach((p, i) => {
      acc = i === 0 ? p + '\\' : acc + (acc.endsWith('\\') ? '' : '\\') + p;
      out.push(`<span class="crumb-sep">›</span><button class="crumb ${i === parts.length - 1 ? 'last' : ''}" data-nav="${esc(acc)}">${esc(p)}</button>`);
    });
  }
  return out.join('');
}
async function loadExplore(path) {
  const e = S.explore;
  e.path = path; e.loading = true; e.error = null;
  if (S.view === 'explore' && !e.listing) render();
  try {
    const L = await invoke('browse', { path });
    if (e.path !== path) return; // usuário já navegou para outro lugar
    e.listing = L; e.lastGood = path;
  } catch (err) {
    e.error = String(err);
  }
  e.loading = false;
  if (S.view === 'explore') render();
}
function goExplore(path) {
  S.filter = ''; $('#search').value = '';
  S.explore.listing = null;
  S.explore.error = null;
  S.explore.path = path;
  if (S.view !== 'explore') setView('explore'); else render();
  viewEl.scrollTop = 0;
}

// ---------------------------------------------------------------------------
// Varredura
// ---------------------------------------------------------------------------
let funTimer = null;
async function startScan() {
  if (S.scanning) {
    await invoke('cancel_scan');
    toast('Parando a varredura…', 'stop');
    return;
  }
  const roots = S.selected.size ? [...S.selected] : null;
  try {
    await invoke('start_scan', { roots });
  } catch (err) {
    toast(String(err), 'alert', true);
    return;
  }
  S.scanning = true;
  S.progress = null;
  setScanUi();
  if (S.view !== 'dashboard') setView('dashboard'); else render();
  let i = 0;
  clearInterval(funTimer);
  funTimer = setInterval(() => {
    const el = $('#sl-msg');
    if (!el) return;
    i = (i + 1) % FUN.length;
    el.style.opacity = 0;
    setTimeout(() => { el.textContent = FUN[i]; el.style.opacity = 1; }, 250);
  }, 2600);
}
function setScanUi() {
  document.body.classList.toggle('scanning', S.scanning);
  const b = $('#btn-scan');
  b.classList.toggle('stop', S.scanning);
  b.querySelector('.ico').innerHTML = ICONS[S.scanning ? 'radar' : 'radar'];
  $('#btn-scan-label').textContent = S.scanning ? 'Parar' : 'Vasculhar';
}
function updateProgressDom() {
  const p = S.progress;
  if (!S.scanning || !p) return;
  const set = (id, v) => { const el = document.getElementById(id); if (el) el.textContent = v; };
  set('sl-bytes', bytes(p.bytes));
  set('sl-files', int(p.files));
  set('sl-dirs', int(p.dirs));
  set('sl-speed', p.elapsed_ms > 300 ? int(Math.round(p.files / (p.elapsed_ms / 1000))) : '—');
  set('sl-path', p.current || 'Preparando…');
  $('#side-foot').innerHTML = `Vasculhando há ${dur(p.elapsed_ms)}<br>${int(p.files)} arquivos até agora`;
}

async function refreshSummary() {
  try { S.summary = await invoke('get_summary'); } catch (e) { console.error(e); }
  const s = S.summary;
  if (s) S.accessOk = s.access_reliable !== false;
  $('#badge-heavy').textContent = s?.has_data ? s.heavy.length : '';
  $('#badge-files').textContent = s?.has_data ? s.files.length : '';
  $('#badge-clean').textContent = s?.has_data ? s.suggestions.filter((x) => !x.protected).length : '';
  if (s?.has_data && !S.scanning) {
    $('#side-foot').innerHTML = `Última varredura ${ago(s.finished_at)}<br>${bytes(s.total_bytes)} em ${dur(s.duration_ms)}`;
  }
}
async function refreshDrives() {
  try { S.drives = await invoke('list_drives'); } catch (e) { S.drives = []; }
  if (!S.selected.size) S.drives.forEach((d) => S.selected.add(d.root));
  renderDriveChips();
}
function renderDriveChips() {
  $('#drive-chips').innerHTML = S.drives.map((d) => {
    const used = d.total - d.free;
    return `<div class="drive-chip ${S.selected.has(d.root) ? 'on' : ''}" data-drive="${esc(d.root)}">
      <span class="check"></span>
      <div class="dmeta"><div class="dname">${esc(d.letter)}: <span style="font-weight:400;color:var(--text-3);font-size:12px">${esc(d.label)}</span></div>
        <div class="dsub num">${bytes(d.free)} livres</div>
        <div class="mini-bar"><i style="width:${pct(used, d.total)}%"></i></div></div>
    </div>`;
  }).join('');
}

// ---------------------------------------------------------------------------
// Remoção
// ---------------------------------------------------------------------------
let pending = null;
let ctxReq = 0;
const RISK_ICON = ['shield', 'alert', 'skull'];

function ctxHtml(c) {
  const comp = (c.composition || []).slice(0, 5).map(([n, b]) => `<span>${esc(n)} · ${bytes(b)}</span>`).join('');
  return `<div class="ctx r${Math.min(2, c.risk)}">
    <div class="ctx-head">
      <div class="ctx-ico">${icon(c.icon || 'folder')}</div>
      <div><div class="ctx-kind">${esc(c.kind)}</div><div class="ctx-owner">${c.owner ? 'De: ' + esc(c.owner) + ' · ' : ''}${c.is_dir ? `${int(c.files)} arquivos` : 'arquivo'}${c.recreatable ? ' · recriável' : ''}</div></div>
      <span class="risk-chip">${esc(c.risk_label)}</span>
    </div>
    <div class="ctx-verdict">${esc(c.verdict)}</div>
    ${c.reasons?.length ? `<ul class="ctx-reasons">${c.reasons.map((r) => `<li>${esc(r)}</li>`).join('')}</ul>` : ''}
    ${comp ? `<div class="ctx-comp">${comp}</div>` : ''}
  </div>`;
}

/** mode: 'delete' | 'info'.  d: {path,name,size,isDir,title?,extra?:string[]} */
function openDelete(d, mode = 'delete') {
  pending = { ...d, mode, ctx: null };
  const info = mode === 'info';
  $('#modal-icon').innerHTML = icon(info ? 'scan' : 'trash');
  $('#modal-icon').style.background = info ? 'linear-gradient(135deg,#ffc27a,#ff8a3d)' : '';
  $('#modal-title').textContent = d.title || (info ? 'O que é isso?' : d.isDir ? 'Remover esta pasta?' : 'Remover este arquivo?');
  $('#modal-name').textContent = d.name;
  $('#modal-path').textContent = d.path;
  $('#modal-size').textContent = d.size ? bytes(d.size) : '';
  $('#modal-extra').innerHTML = d.extra?.length ? `<ul>${d.extra.map((w) => `<li>${esc(w)}</li>`).join('')}</ul>` : '';
  $('#modal-ctx').innerHTML = `<div class="ctx-loading"><span class="spinner" style="width:18px;height:18px"></span> Analisando o contexto…</div>`;
  $('#modal-warn').innerHTML = info ? '' : d.isDir
    ? 'Tudo o que está dentro também será removido. Por padrão vai para a <b>Lixeira</b> (dá pra recuperar, mas o espaço só é liberado quando você esvaziar).'
    : 'Vai para a <b>Lixeira</b> (dá pra recuperar, mas o espaço só é liberado quando você esvaziar).';
  $('#modal-check').checked = false;
  $('#modal-risk').checked = false;
  $('#modal-risk-wrap').hidden = true;
  $('#modal-check-wrap').hidden = info;
  $('#modal-cancel').textContent = info ? 'Fechar' : 'Cancelar';
  syncModalBtn();
  $('#modal').hidden = false;
  const req = ++ctxReq;
  invoke('analyze_path', { path: d.path })
    .then((c) => {
      if (req !== ctxReq || !pending) return;
      pending.ctx = c;
      if (!pending.size && c.size) $('#modal-size').textContent = bytes(c.size);
      $('#modal-ctx').innerHTML = ctxHtml(c);
      $('#modal-risk-wrap').hidden = info || c.risk < 2 || c.risk_label === 'Protegido';
      syncModalBtn();
    })
    .catch((e) => { if (req === ctxReq) $('#modal-ctx').innerHTML = `<div class="ctx-loading">${icon('alert')} Não consegui analisar: ${esc(String(e))}</div>`; });
}
function bulkCtxHtml(items, ctxs) {
  const by = [[], [], []];
  ctxs.forEach((c, i) => { if (c) by[Math.min(2, c.risk)].push({ it: items[i], c }); });
  const max = by[2].length ? 2 : by[1].length ? 1 : 0;
  const block = (r, title) => by[r].length ? `<div class="bulk-risk r${r}"><div class="bulk-risk-t">${title} (${by[r].length})</div>
    ${by[r].slice(0, 6).map(({ it, c }) => `<div class="bulk-row"><b>${esc(it.name)}</b> — ${esc(c.kind)}. <span>${esc(c.verdict)}</span></div>`).join('')}
    ${by[r].length > 6 ? `<div class="hint">+ ${by[r].length - 6} itens</div>` : ''}</div>` : '';
  return `<div class="ctx r${max}">
    <div class="ctx-head">
      <div class="ctx-ico">${icon('scan')}</div>
      <div><div class="ctx-kind">Análise de ${items.length} itens</div>
        <div class="ctx-owner">${by[0].length} baixo risco · ${by[1].length} atenção · ${by[2].length} alto risco</div></div>
      <span class="risk-chip">${['Baixo risco', 'Atenção', 'Alto risco'][max]}</span>
    </div>
    ${block(2, 'Alto risco')}${block(1, 'Atenção')}
    ${max === 0 ? '<div class="ctx-verdict">Tudo parece seguro de apagar (caches, temporários e coisas que se recriam).</div>' : ''}
  </div>`;
}
async function openBulk() {
  const items = dedupPicked();
  if (!items.length) return;
  const total = items.reduce((a, i) => a + i.size, 0);
  pending = { mode: 'bulk', items, ctxs: null };
  $('#modal-icon').innerHTML = icon('trash');
  $('#modal-icon').style.background = '';
  $('#modal-title').textContent = `Excluir ${items.length} ${items.length === 1 ? 'item' : 'itens'}?`;
  $('#modal-name').textContent = '';
  $('#modal-path').textContent = '';
  $('#modal-size').textContent = bytes(total);
  $('#modal-extra').innerHTML = `<div class="bulk-list">${items.slice(0, 8).map((i) => `<div><span>${icon(i.isDir ? 'folder' : 'file')}<i>${esc(i.name)}</i></span><b class="num">${bytes(i.size)}</b></div>`).join('')}
    ${items.length > 8 ? `<div class="hint">+ ${items.length - 8} itens</div>` : ''}</div>`;
  $('#modal-ctx').innerHTML = `<div class="ctx-loading"><span class="spinner" style="width:18px;height:18px"></span> Analisando o contexto de ${items.length} itens…</div>`;
  $('#modal-warn').innerHTML = 'Pastas levam tudo o que está dentro. Por padrão vai para a <b>Lixeira</b> (o espaço só é liberado quando você esvaziar).';
  $('#modal-check').checked = false;
  $('#modal-risk').checked = false;
  $('#modal-risk-wrap').hidden = true;
  $('#modal-check-wrap').hidden = false;
  $('#modal-cancel').textContent = 'Cancelar';
  syncModalBtn();
  $('#modal').hidden = false;
  const req = ++ctxReq;
  const ctxs = [];
  for (let i = 0; i < items.length; i += 6) {
    const part = await Promise.all(items.slice(i, i + 6).map((it) => invoke('analyze_path', { path: it.path }).catch(() => null)));
    if (req !== ctxReq || !pending) return;
    ctxs.push(...part);
    $('#modal-ctx').innerHTML = `<div class="ctx-loading"><span class="spinner" style="width:18px;height:18px"></span> Analisando ${ctxs.length}/${items.length}…</div>`;
  }
  pending.ctxs = ctxs;
  $('#modal-ctx').innerHTML = bulkCtxHtml(items, ctxs);
  $('#modal-risk-wrap').hidden = !ctxs.some((c) => c && c.risk >= 2);
  syncModalBtn();
}
function syncModalBtn() {
  const ok = $('#modal-ok');
  if (!pending) return;
  if (pending.mode === 'bulk') {
    const perm = $('#modal-check').checked;
    const n = pending.items.length;
    const c = pending.ctxs;
    ok.className = 'btn ' + (perm ? 'danger' : 'primary');
    ok.innerHTML = !c ? `<span class="spinner" style="width:16px;height:16px"></span> Analisando…`
      : `${icon('trash')} ${perm ? `Apagar ${n} de vez` : `Mover ${n} para a Lixeira`}`;
    ok.disabled = !c || (c.some((x) => x && x.risk >= 2) && !$('#modal-risk').checked);
    return;
  }
  const c = pending.ctx;
  if (pending.mode === 'info') {
    const prot = c && c.risk_label === 'Protegido';
    ok.className = 'btn ' + (prot ? 'ghost' : 'subtle');
    ok.innerHTML = prot ? `${icon('lock')} Protegido` : `${icon('trash')} Remover…`;
    ok.disabled = !c || prot;
    return;
  }
  const perm = $('#modal-check').checked;
  ok.className = 'btn ' + (perm ? 'danger' : 'primary');
  ok.innerHTML = perm ? `${icon('trash')} Apagar de vez` : `${icon('trash')} Mover para a Lixeira`;
  const needRisk = c && c.risk >= 2;
  ok.disabled = !c || c.risk_label === 'Protegido' || (needRisk && !$('#modal-risk').checked);
  if (!c) ok.innerHTML = `<span class="spinner" style="width:16px;height:16px"></span> Analisando…`;
  else if (c.risk_label === 'Protegido') ok.innerHTML = `${icon('lock')} Protegido`;
}
function closeModal() { $('#modal').hidden = true; pending = null; ctxReq++; }
async function confirmBulk() {
  const d = pending;
  const permanent = $('#modal-check').checked;
  const ok = $('#modal-ok');
  ok.disabled = true; $('#modal-cancel').disabled = true;
  let freed = 0, done = 0;
  const errs = [];
  for (const it of d.items) {
    ok.innerHTML = `<span class="spinner" style="width:16px;height:16px"></span> Removendo ${done + 1}/${d.items.length}…`;
    try {
      const r = await invoke('delete_path', { path: it.path, permanent });
      freed += r.freed;
    } catch (e) {
      errs.push(`${it.name}: ${e}`);
    }
    done++;
  }
  ok.disabled = false; $('#modal-cancel').disabled = false;
  closeModal();
  S.picked.clear();
  const okN = d.items.length - errs.length;
  if (okN) {
    toast(`${okN} ${okN === 1 ? 'item removido' : 'itens removidos'} · ${bytes(freed)} ${permanent ? 'liberados!' : 'foram para a Lixeira.'}`, 'sparkle');
    sparkle(S.lastClick.x, S.lastClick.y);
  }
  if (errs.length) toast(`${errs.length} não ${errs.length === 1 ? 'pôde' : 'puderam'} ser removido(s): ${errs[0]}${errs.length > 1 ? '…' : ''}`, 'alert', true);
  await Promise.all([refreshSummary(), refreshDrives()]);
  if (S.view === 'explore') await loadExplore(S.explore.path); else rerenderKeepScroll();
}
async function confirmDelete() {
  if (!pending) return;
  if (pending.mode === 'bulk') return confirmBulk();
  if (pending.mode === 'info') { const d = pending; closeModal(); return openDelete({ ...d, title: null }, 'delete'); }
  const d = pending;
  const permanent = $('#modal-check').checked;
  const ok = $('#modal-ok');
  ok.disabled = true; $('#modal-cancel').disabled = true;
  ok.innerHTML = `<span class="spinner" style="width:16px;height:16px"></span> Removendo…`;
  try {
    const r = await invoke('delete_path', { path: d.path, permanent });
    closeModal();
    toast(`${bytes(r.freed)} ${permanent ? 'liberados!' : 'foram para a Lixeira (esvazie para liberar o espaço).'}`, 'sparkle');
    sparkle(S.lastClick.x, S.lastClick.y);
    if (S.games.data) {
      const lp = d.path.toLowerCase();
      S.games.data.games = S.games.data.games.filter((g) => g.path.toLowerCase() !== lp);
    }
  } catch (err) {
    closeModal();
    toast(String(err), 'alert', true);
  } finally {
    ok.disabled = false; $('#modal-cancel').disabled = false;
  }
  await Promise.all([refreshSummary(), refreshDrives()]);
  if (S.view === 'explore') { await loadExplore(S.explore.path); } else render();
}

// ---------------------------------------------------------------------------
// Grupos de limpeza (Limpeza rápida e Arquivos de jogos)
// ---------------------------------------------------------------------------
const nsState = (ns) => (ns === 'junk' ? S.junk : S.games);
const nsGroups = (ns) => nsState(ns).data?.groups || [];
function selectDefaults(ns) {
  const st = nsState(ns);
  st.sel = new Set();
  nsGroups(ns).forEach((g) => g.items.forEach((i) => { if (i.selected) st.sel.add(i.id); }));
}
function selectedBytes(ns) {
  const sel = nsState(ns).sel;
  let b = 0, n = 0;
  nsGroups(ns).forEach((g) => g.items.forEach((i) => { if (sel.has(i.id)) { b += i.size; n++; } }));
  return [b, n];
}
const isRealPath = (p) => /^[a-zA-Z]:\\|^\//.test(p || '');
function groupsHtml(ns) {
  const sel = nsState(ns).sel;
  return nsGroups(ns).map((g) => {
    const ids = g.items.map((i) => i.id);
    const n = ids.filter((id) => sel.has(id)).length;
    const st = n === 0 ? '' : n === ids.length ? 'on' : 'mixed';
    const selB = g.items.filter((i) => sel.has(i.id)).reduce((a, i) => a + i.size, 0);
    const key = ns + '|' + g.id;
    const exp = S.expanded.has(key);
    const items = exp ? g.items : g.items.slice(0, 4);
    return `<div class="glass card cgroup spot">
      <div class="cg-head" data-gtoggle="${key}">
        <span class="cbox ${st}"></span>
        <div class="ficon">${icon(g.icon)}</div>
        <div class="meta"><div class="n">${esc(g.title)}</div><div class="p2">${esc(g.description)}</div></div>
        <div class="size num">${bytes(selB)}<small>de ${bytes(g.size)}</small></div>
      </div>
      <div class="cg-items">
        ${items.map((i) => `<div class="citem" data-itoggle="${ns}|${i.id}">
          <span class="cbox ${sel.has(i.id) ? 'on' : ''}"></span>
          <div class="meta"><div class="n">${esc(i.label)}</div><div class="p" title="${esc(i.path)}">${esc(i.note || i.path)}</div></div>
          <div class="size num">${bytes(i.size)}<small>${i.count ? int(i.count) + ' itens' : ''}</small></div>
          ${isRealPath(i.path) ? `<button class="ibtn" data-act="open" data-path="${esc(i.path)}" data-dir="1" data-tip="Abrir no Explorador">${icon('external')}</button>` : '<span></span>'}
        </div>`).join('')}
        ${g.items.length > 4 ? `<button class="link" style="align-self:flex-start" data-gexpand="${key}">${exp ? 'Mostrar menos' : `Ver mais ${g.items.length - 4}`}</button>` : ''}
      </div>
    </div>`;
  }).join('');
}
function cleanBar(ns) {
  const [b, n] = selectedBytes(ns);
  return `<div class="cleanbar glass" ${ns === 'games' ? 'style="position:static"' : ''}>
    <div class="grow">Selecionado: <b class="num">${bytes(b)}</b> em ${int(n)} ${n === 1 ? 'item' : 'itens'}</div>
    <label class="switch" title="Na Lixeira o espaço só é liberado quando você esvaziar"><input type="checkbox" data-trash ${S.toTrash ? 'checked' : ''}><span class="tr"></span>Mandar para a Lixeira</label>
    <button class="btn primary" data-clean="${ns}" ${n === 0 || nsState(ns).running ? 'disabled' : ''}>${nsState(ns).running ? '<span class="spinner" style="width:16px;height:16px"></span> Limpando…' : `${icon('bolt')} Limpar ${bytes(b)}`}</button>
  </div>`;
}
function rerenderKeepScroll() { const y = viewEl.scrollTop; render(); viewEl.scrollTop = y; }

async function runClean(ns) {
  const st = nsState(ns);
  const ids = [...st.sel];
  if (!ids.length) return;
  st.running = true; rerenderKeepScroll();
  try {
    const r = await invoke('clean_run', { ids, toTrash: S.toTrash });
    let msg = `${bytes(r.freed)} ${S.toTrash ? 'foram para a Lixeira' : 'liberados!'} · ${int(r.removed)} itens`;
    if (r.skipped) msg += ` · ${int(r.skipped)} em uso foram pulados`;
    toast(msg, 'sparkle');
    sparkle(S.lastClick.x, S.lastClick.y);
  } catch (e) {
    toast(String(e), 'alert', true);
  }
  st.running = false;
  refreshDrives(); refreshSummary();
  if (ns === 'junk') await loadJunk(); else await loadGames();
}

// ----- Limpeza rápida -----
async function loadJunk() {
  S.junk.loading = true;
  if (S.view === 'quick') rerenderKeepScroll();
  try {
    S.junk.data = await invoke('analyze_junk');
    selectDefaults('junk');
  } catch (e) { toast(String(e), 'alert', true); }
  S.junk.loading = false;
  const [b] = selectedBytes('junk');
  $('#badge-quick').textContent = b > 0 ? bytes(b) : '';
  if (S.view === 'quick') rerenderKeepScroll();
}
function renderQuick() {
  const J = S.junk;
  if (!J.data && !J.loading) { loadJunk(); }
  if (!J.data) return `<div class="glass card empty fade-in">
    <div class="orb"><div class="ring"></div><div class="ring r2"></div><svg class="core" viewBox="0 0 48 48">${logoInner()}</svg></div>
    <h2>Procurando lixo…</h2><p>Temporários, caches, backups antigos do Minecraft, relatórios de falha e mais.</p></div>`;
  const [b, n] = selectedBytes('junk');
  return `<div class="fade-in">
    <div class="glass card quick-hero spot">
      <div style="position:relative;z-index:1">
        <div class="kicker">${J.loading ? 'Atualizando…' : 'Limpeza rápida'}</div>
        <div class="big-num num">${bytesParts(J.data.total)[0]}<small>${bytesParts(J.data.total)[1]}</small></div>
        <div class="hero-sub">de lixo encontrado. Os itens marcados são seguros — o que tem algum custo (download de novo, saves, replays) já vem desmarcado.</div>
      </div>
      <div style="position:relative;z-index:1;display:flex;flex-direction:column;gap:10px;align-items:flex-end">
        <button class="btn" data-quick-refresh ${J.loading ? 'disabled' : ''}>${icon('refresh')} Analisar de novo</button>
      </div>
    </div>
    ${J.data.groups.length ? `<div class="cgroups">${groupsHtml('junk')}</div>${cleanBar('junk')}` : '<div class="glass card nothing">Nada pra limpar agora ✨</div>'}
  </div>`;
}

// ----- Jogos -----
async function loadGames() {
  S.games.loading = true;
  if (S.view === 'games') rerenderKeepScroll();
  try {
    S.games.data = await invoke('scan_games');
    selectDefaults('games');
    $('#badge-games').textContent = S.games.data.games.length || '';
  } catch (e) { toast(String(e), 'alert', true); }
  S.games.loading = false;
  if (S.view === 'games') rerenderKeepScroll();
}
function gameCard(g) {
  const lp = g.last_played;
  const days = lp ? Math.floor((Date.now() / 1000 - lp) / DAYS) : null;
  const playTxt = lp ? `Jogado ${rel(lp)}` : 'Sem registro de uso';
  const mc = (g.launcher || '').startsWith('Minecraft');
  const chips = [
    g.launcher !== 'Não oficial' ? `<span class="chip">${icon(mc ? 'cube' : 'gamepad')} ${esc(g.launcher)}</span>` : '',
    g.engine && g.engine !== 'Steam API' && !mc ? `<span class="chip">${esc(g.engine)}</span>` : '',
    g.unofficial ? `<span class="chip red">${icon('skull')} Não oficial</span>` : '',
    g.stale ? `<span class="chip orange">${icon('broom')} Dá pra desinstalar</span>` : '',
    days != null && days < 14 ? `<span class="chip green">Jogando</span>` : '',
    g.playtime_min ? `<span class="chip">${icon('clock')} ${g.playtime_min >= 60 ? int(Math.round(g.playtime_min / 60)) + ' h' : g.playtime_min + ' min'} jogadas</span>` : '',
  ].join('');
  const warns = [...(g.stale_reason ? [g.stale_reason] : []), ...g.warnings];
  if (g.markers?.length) warns.push('Indícios: ' + g.markers.join(', '));
  return `<div class="glass card gcard spot ${g.stale ? 'stale' : ''} ${g.unofficial ? 'unof' : ''}">
    <div class="g-top">
      <div class="g-ico">${icon(mc ? 'cube' : 'gamepad')}</div>
      <div style="min-width:0"><div class="g-name">${esc(g.name)}</div>
        <div class="g-sub" title="${esc(g.last_played_source || '')}">${playTxt}${lp ? ` · ${fdate(lp)}` : ''}</div></div>
      <div class="g-size num">${bytes(g.size)}</div>
    </div>
    <div class="g-meta">${chips}</div>
    ${warns.length ? `<div class="g-warn"><ul>${warns.map((w) => `<li>${esc(w)}</li>`).join('')}</ul></div>` : ''}
    ${g.saves?.length ? `<div class="g-saves"><b>Saves:</b> ${g.saves.map(esc).join('<br>')}</div>` : ''}
    <div class="g-acts">
      <button class="btn ${g.stale || g.unofficial ? 'primary' : ''}" data-game-act="uninstall" data-id="${g.id}">${icon(g.uninstall_kind === 'folder' ? 'trash' : 'external')} ${esc(g.uninstall_label)}</button>
      <span class="grow"></span>
      <button class="ibtn" data-act="ctx" data-path="${esc(g.path)}" data-name="${esc(g.name)}" data-size="${g.size}" data-dir="1" data-tip="Analisar">${icon('scan')}</button>
      <button class="ibtn" data-act="explore" data-path="${esc(g.path)}" data-dir="1" data-tip="Ver conteúdo">${icon('enter')}</button>
      <button class="ibtn" data-act="open" data-path="${esc(g.path)}" data-dir="1" data-tip="Abrir no Explorador">${icon('external')}</button>
    </div>
  </div>`;
}
function renderGames() {
  const G = S.games;
  if (!G.data && !G.loading) { loadGames(); }
  if (!G.data) return `<div class="glass card empty fade-in">
    <div class="orb"><div class="ring"></div><div class="ring r2"></div><svg class="core" viewBox="0 0 48 48">${logoInner()}</svg></div>
    <h2>Procurando jogos…</h2><p>Steam, Epic, GOG, Xbox, EA, Ubisoft, instâncias de Minecraft e jogos soltos em pastas.</p></div>`;
  const all = G.data.games;
  const stale = all.filter((g) => g.stale), unof = all.filter((g) => g.unofficial);
  const staleB = stale.reduce((a, g) => a + g.size, 0);
  const filesB = G.data.groups.reduce((a, g) => a + g.size, 0);
  let list = all.filter(matches);
  if (G.filter === 'stale') list = list.filter((g) => g.stale);
  if (G.filter === 'unof') list = list.filter((g) => g.unofficial);
  if (G.filter === 'nolauncher') list = list.filter((g) => g.uninstall_kind === 'folder');
  if (G.sort === 'old') list = [...list].sort((a, b) => (a.last_played || 0) - (b.last_played || 0));
  return `<div class="fade-in">
    <div class="gstats">
      <div class="glass gstat spot"><div class="v num">${int(all.length)}</div><div class="l">jogos instalados</div><div class="s">${bytes(all.reduce((a, g) => a + g.size, 0))} no total</div></div>
      <div class="glass gstat spot"><div class="v num">${int(stale.length)}</div><div class="l">parados há +3 meses</div><div class="s">${bytes(staleB)} pra liberar</div></div>
      <div class="glass gstat spot"><div class="v num">${int(unof.length)}</div><div class="l">versões não oficiais</div><div class="s">sem desinstalador da loja</div></div>
      <div class="glass gstat spot"><div class="v num">${bytes(filesB)}</div><div class="l">arquivos de jogos limpáveis</div><div class="s">backups, logs, sobras</div></div>
    </div>
    ${!G.data.used_scan ? `<div class="banner">${icon('info')} Faça uma <b>varredura</b> para eu achar também jogos em pastas fora do comum (crack/repack costumam ficar soltos).</div>` : ''}
    <div class="toolbar">
      <div class="seg">
        <button class="${G.filter === 'all' ? 'on' : ''}" data-gfilter="all">Todos</button>
        <button class="${G.filter === 'stale' ? 'on' : ''}" data-gfilter="stale">Parados há muito tempo</button>
        <button class="${G.filter === 'unof' ? 'on' : ''}" data-gfilter="unof">Não oficiais</button>
        <button class="${G.filter === 'nolauncher' ? 'on' : ''}" data-gfilter="nolauncher">Sem desinstalador</button>
      </div>
      <div style="display:flex;gap:10px;align-items:center">
        <select class="sel" id="g-sort"><option value="size" ${G.sort === 'size' ? 'selected' : ''}>Maior primeiro</option><option value="old" ${G.sort === 'old' ? 'selected' : ''}>Mais tempo sem jogar</option></select>
        <button class="btn" data-games-refresh ${G.loading ? 'disabled' : ''}>${icon('refresh')} ${G.loading ? 'Atualizando…' : 'Atualizar'}</button>
      </div>
    </div>
    <div class="ggrid">${list.map(gameCard).join('') || '<div class="nothing">Nenhum jogo aqui.</div>'}</div>
    ${G.data.groups.length ? `<div class="section-title">${icon('archive')} Arquivos de jogos</div>
      <div class="cgroups">${groupsHtml('games')}</div>${cleanBar('games')}` : ''}
  </div>`;
}
async function uninstallGame(id) {
  const g = S.games.data?.games.find((x) => x.id === id);
  if (!g) return;
  if (g.uninstall_kind === 'folder') {
    return openDelete({ path: g.path, name: g.name, size: g.size, isDir: true, title: `Desinstalar ${g.name}?`, extra: g.warnings });
  }
  try { toast(await invoke('game_uninstall', { id }), 'gamepad'); } catch (e) { toast(String(e), 'alert', true); }
}

// ---------------------------------------------------------------------------
// Toasts e faíscas
// ---------------------------------------------------------------------------
function toast(msg, ic = 'info', err = false) {
  const t = document.createElement('div');
  t.className = 'toast' + (err ? ' err' : '');
  t.innerHTML = `${icon(ic)}<span>${esc(msg)}</span>`;
  $('#toasts').appendChild(t);
  setTimeout(() => { t.classList.add('out'); setTimeout(() => t.remove(), 300); }, err ? 7000 : 4200);
}
function sparkle(x, y) {
  const box = $('#sparkles');
  for (let i = 0; i < 26; i++) {
    const s = document.createElement('span');
    s.className = 'spark';
    const a = Math.random() * Math.PI * 2, r = 50 + Math.random() * 110;
    s.style.left = x + 'px'; s.style.top = y + 'px';
    s.style.setProperty('--dx', Math.cos(a) * r + 'px');
    s.style.setProperty('--dy', Math.sin(a) * r + 'px');
    s.style.background = [PAL.acc2, PAL.acc, PAL.hi, PAL.soft][i % 4];
    s.style.animationDelay = Math.random() * 120 + 'ms';
    box.appendChild(s);
    setTimeout(() => s.remove(), 1200);
  }
}

// ---------------------------------------------------------------------------
// Eventos
// ---------------------------------------------------------------------------
document.addEventListener('pointerdown', (e) => { S.lastClick = { x: e.clientX, y: e.clientY }; }, true);

document.addEventListener('mousemove', (e) => {
  const g = e.target.closest && e.target.closest('.glass.spot');
  if (!g) return;
  const r = g.getBoundingClientRect();
  g.style.setProperty('--mx', e.clientX - r.left + 'px');
  g.style.setProperty('--my', e.clientY - r.top + 'px');
});

$('#nav').addEventListener('click', (e) => {
  const b = e.target.closest('.nav-item');
  if (!b) return;
  if (b.dataset.view === 'explore' && S.view !== 'explore' && !S.explore.listing) S.explore.path = '';
  setView(b.dataset.view);
});

$('#nav2').addEventListener('click', (e) => {
  const b = e.target.closest('.nav-item');
  if (b) setView(b.dataset.view);
});

$('#drive-chips').addEventListener('click', (e) => {
  const c = e.target.closest('.drive-chip');
  if (!c || S.scanning) return;
  const r = c.dataset.drive;
  if (S.selected.has(r)) { if (S.selected.size > 1) S.selected.delete(r); else toast('Deixe pelo menos um disco marcado.', 'info'); }
  else S.selected.add(r);
  renderDriveChips();
});

$('#btn-scan').addEventListener('click', startScan);

let searchT;
$('#search').addEventListener('input', (e) => {
  clearTimeout(searchT);
  searchT = setTimeout(() => { S.filter = e.target.value.trim(); render(); }, 130);
});

viewEl.addEventListener('click', async (e) => {
  const btn = e.target.closest('[data-act]');
  if (btn) {
    e.stopPropagation();
    const d = { path: btn.dataset.path, name: btn.dataset.name, size: +btn.dataset.size, isDir: btn.dataset.dir === '1' };
    switch (btn.dataset.act) {
      case 'scan': return startScan();
      case 'explore': return goExplore(d.path);
      case 'open':
        try { await invoke('open_in_explorer', { path: d.path }); } catch (err) { toast(String(err), 'alert', true); }
        return;
      case 'del': return openDelete(d);
      case 'ctx': return openDelete(d, 'info');
    }
    return;
  }
  const pal = e.target.closest('[data-palette]');
  if (pal) { SETTINGS.palette = pal.dataset.palette; saveSettings(); applyPalette(SETTINGS.palette); return rerenderKeepScroll(); }
  if (e.target.closest('[data-multi]')) { S.multi = !S.multi; S.picked.clear(); return rerenderKeepScroll(); }
  if (e.target.closest('[data-pick-all]')) return togglePickAll();
  if (e.target.closest('[data-pick-clear]')) { S.picked.clear(); return rerenderKeepScroll(); }
  if (e.target.closest('[data-bulk-del]')) return openBulk();
  const pk = e.target.closest('[data-pick]');
  if (pk) return togglePick(pk.dataset.pick);
  if (S.multi) {
    const pr = e.target.closest('[data-pickpath]');
    if (pr) return togglePick(pr.dataset.pickpath);
  }
  const ga = e.target.closest('[data-game-act]');
  if (ga) return uninstallGame(ga.dataset.id);
  const it = e.target.closest('[data-itoggle]');
  if (it) {
    const [ns, id] = it.dataset.itoggle.split('|');
    const sel = nsState(ns).sel;
    sel.has(id) ? sel.delete(id) : sel.add(id);
    return rerenderKeepScroll();
  }
  const gt = e.target.closest('[data-gtoggle]');
  if (gt) {
    const [ns, gid] = gt.dataset.gtoggle.split('|');
    const g = nsGroups(ns).find((x) => x.id === gid);
    const sel = nsState(ns).sel;
    const allOn = g.items.every((i) => sel.has(i.id));
    g.items.forEach((i) => (allOn ? sel.delete(i.id) : sel.add(i.id)));
    return rerenderKeepScroll();
  }
  const gx = e.target.closest('[data-gexpand]');
  if (gx) { const k = gx.dataset.gexpand; S.expanded.has(k) ? S.expanded.delete(k) : S.expanded.add(k); return rerenderKeepScroll(); }
  const cl = e.target.closest('[data-clean]');
  if (cl) return runClean(cl.dataset.clean);
  if (e.target.closest('[data-quick-refresh]')) return loadJunk();
  if (e.target.closest('[data-games-refresh]')) return loadGames();
  const gf = e.target.closest('[data-gfilter]');
  if (gf) { S.games.filter = gf.dataset.gfilter; return rerenderKeepScroll(); }
  const df = e.target.closest('[data-df]');
  if (df) { S.date.field = df.dataset.df; return rerenderKeepScroll(); }
  const go = e.target.closest('[data-go]');
  if (go) return setView(go.dataset.go);
  const hv = e.target.closest('[data-heavy]');
  if (hv) { S.heavyMode = hv.dataset.heavy; return render(); }
  const nav = e.target.closest('[data-nav]');
  if (nav && (nav.dataset.nav !== '' || nav.classList.contains('crumb') || nav.classList.contains('btn'))) {
    if (nav.tagName === 'I' && !nav.dataset.nav) return;
    return goExplore(nav.dataset.nav);
  }
  const ex = e.target.closest('[data-explore]');
  if (ex) return goExplore(ex.dataset.explore);
});

viewEl.addEventListener('change', (e) => {
  const t = e.target;
  if (t.id === 'df-preset') S.date.preset = t.value;
  else if (t.id === 'df-sort') S.date.sort = t.value;
  else if (t.id === 'df-from') S.date.from = t.value;
  else if (t.id === 'df-to') S.date.to = t.value;
  else if (t.id === 'g-sort') S.games.sort = t.value;
  else if (t.matches('[data-trash]')) { S.toTrash = t.checked; return; }
  else if (t.matches('[data-fx]')) { SETTINGS[t.dataset.fx] = t.checked; saveSettings(); applyEffects(); return; }
  else return;
  rerenderKeepScroll();
});

$('#modal-check').addEventListener('change', syncModalBtn);
$('#modal-risk').addEventListener('change', syncModalBtn);
$('#modal-cancel').addEventListener('click', closeModal);
$('#modal-ok').addEventListener('click', confirmDelete);
$('#modal').addEventListener('click', (e) => { if (e.target.id === 'modal') closeModal(); });

document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && !$('#modal').hidden) return closeModal();
  if (e.key === 'F5') { e.preventDefault(); if (!S.scanning) startScan(); return; }
  if (e.ctrlKey && e.key.toLowerCase() === 'f') { e.preventDefault(); $('#search').focus(); return; }
  const typing = document.activeElement && document.activeElement.tagName === 'INPUT';
  if (e.key === 'Backspace' && !typing && S.view === 'explore' && S.explore.listing && S.explore.listing.parent != null) {
    e.preventDefault();
    goExplore(S.explore.listing.parent);
  }
});
document.addEventListener('contextmenu', (e) => { if (!e.target.closest('input')) e.preventDefault(); });

// ---------------------------------------------------------------------------
// Início
// ---------------------------------------------------------------------------
(async function init() {
  applyPalette(SETTINGS.palette);
  applyEffects();
  hydrateIcons();
  await listen('scan-progress', (ev) => { S.progress = ev.payload; updateProgressDom(); });
  await listen('scan-done', async (ev) => {
    S.scanning = false;
    clearInterval(funTimer);
    setScanUi();
    await Promise.all([refreshSummary(), refreshDrives()]);
    S.explore.listing = null;
    S.games.data = null;
    render();
    const s = S.summary;
    if (ev.payload.cancelled) toast('Varredura interrompida — mostrando resultados parciais.', 'stop');
    else {
      toast(`Pronto! ${bytes(s.total_bytes)} garimpados em ${dur(ev.payload.duration_ms)}.`, 'sparkle');
      sparkle(innerWidth - 120, 50);
    }
  });
  await refreshDrives();
  await refreshSummary();
  if (S.summary?.scanning) { S.scanning = true; setScanUi(); }
  render();
  loadJunk(); // calcula o badge da Limpeza rápida em segundo plano
})();
