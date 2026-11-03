const P = {
  home:'<path d="m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><polyline points="9 22 9 12 15 12 15 22"/>',
  compass:'<circle cx="12" cy="12" r="10"/><polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76"/>',
  rss:'<path d="M4 11a9 9 0 0 1 9 9"/><path d="M4 4a16 16 0 0 1 16 16"/><circle cx="5" cy="19" r="1"/>',
  upload:'<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="17 8 12 3 7 8"/><line x1="12" x2="12" y1="3" y2="15"/>',
  library:'<path d="m16 6 4 14"/><path d="M12 6v14"/><path d="M8 8v12"/><path d="M4 4v16"/>',
  search:'<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>',
  play:'<polygon points="6 3 20 12 6 21 6 3"/>',
  pause:'<rect x="14" y="4" width="4" height="16" rx="1"/><rect x="6" y="4" width="4" height="16" rx="1"/>',
  prev:'<polygon points="19 20 9 12 19 4 19 20"/><line x1="5" x2="5" y1="19" y2="5"/>',
  next:'<polygon points="5 4 15 12 5 20 5 4"/><line x1="19" x2="19" y1="5" y2="19"/>',
  shuffle:'<path d="M2 18h1.4c1.3 0 2.5-.6 3.3-1.7l6.1-8.6c.7-1.1 2-1.7 3.3-1.7H22"/><path d="m18 2 4 4-4 4"/><path d="M2 6h1.9c1.5 0 2.9.9 3.6 2.2"/><path d="M22 18h-5.9c-1.3 0-2.6-.7-3.3-1.8l-.5-.8"/><path d="m18 14 4 4-4 4"/>',
  repeat:'<path d="m17 2 4 4-4 4"/><path d="M3 11v-1a4 4 0 0 1 4-4h14"/><path d="m7 22-4-4 4-4"/><path d="M21 13v1a4 4 0 0 1-4 4H3"/>',
  heart:'<path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/>',
  more:'<circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/>',
  queue:'<path d="M21 15V6"/><path d="M18.5 18a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z"/><path d="M12 12H3"/><path d="M16 6H3"/><path d="M12 18H3"/>',
  vol:'<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/>',
  mic:'<path d="M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2"/><line x1="12" x2="12" y1="19" y2="22"/>',
  device:'<rect width="20" height="14" x="2" y="3" rx="2"/><line x1="8" x2="16" y1="21" y2="21"/><line x1="12" x2="12" y1="17" y2="21"/>',
  dl:'<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/>',
  share:'<circle cx="18" cy="5" r="3"/><circle cx="6" cy="12" r="3"/><circle cx="18" cy="19" r="3"/><line x1="8.59" x2="15.42" y1="13.51" y2="17.49"/><line x1="15.41" x2="8.59" y1="6.51" y2="10.49"/>',
  plus:'<path d="M5 12h14"/><path d="M12 5v14"/>',
  x:'<path d="M18 6 6 18"/><path d="m6 6 12 12"/>',
  chevL:'<path d="m15 18-6-6 6-6"/>',
  chevR:'<path d="m9 18 6-6-6-6"/>',
  chevD:'<path d="m6 9 6 6 6-6"/>',
  check:'<path d="M20 6 9 17l-5-5"/>',
  user:'<path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/>',
  disc:'<circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="2"/>',
  video:'<path d="m16 13 5.223 3.482a.5.5 0 0 0 .777-.416V7.87a.5.5 0 0 0-.752-.432L16 10.5"/><rect x="2" y="6" width="14" height="12" rx="2"/>',
  trash:'<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/>',
  alert:'<circle cx="12" cy="12" r="10"/><line x1="12" x2="12" y1="8" y2="12"/><line x1="12" x2="12.01" y1="16" y2="16"/>',
  ok:'<circle cx="12" cy="12" r="10"/><path d="m9 12 2 2 4-4"/>',
  wifioff:'<path d="M12 20h.01"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/><path d="M5 12.859a10 10 0 0 1 5.17-2.69"/><path d="M19 12.859a10 10 0 0 0-2.007-1.523"/><path d="M2 8.82a15 15 0 0 1 4.177-2.643"/><path d="M22 8.82a15 15 0 0 0-11.288-3.764"/><path d="m2 2 20 20"/>',
  clock:'<circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/>',
  folder:'<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>',
  sort:'<path d="m21 16-4 4-4-4"/><path d="M17 20V4"/><path d="m3 8 4-4 4 4"/><path d="M7 4v16"/>',
  radio:'<path d="M4.9 19.1C1 15.2 1 8.8 4.9 4.9"/><path d="M7.8 16.2c-2.3-2.3-2.3-6.1 0-8.5"/><circle cx="12" cy="12" r="2"/><path d="M16.2 7.8c2.3 2.3 2.3 6.1 0 8.5"/><path d="M19.1 4.9C23 8.8 23 15.1 19.1 19"/>',
  link:'<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>',
  music:'<path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/>',
  list:'<line x1="8" x2="21" y1="6" y2="6"/><line x1="8" x2="21" y1="12" y2="12"/><line x1="8" x2="21" y1="18" y2="18"/><line x1="3" x2="3.01" y1="6" y2="6"/><line x1="3" x2="3.01" y1="12" y2="12"/><line x1="3" x2="3.01" y1="18" y2="18"/>',
  sliders:'<line x1="4" x2="4" y1="21" y2="14"/><line x1="4" x2="4" y1="10" y2="3"/><line x1="12" x2="12" y1="21" y2="12"/><line x1="12" x2="12" y1="8" y2="3"/><line x1="20" x2="20" y1="21" y2="16"/><line x1="20" x2="20" y1="12" y2="3"/><line x1="2" x2="6" y1="14" y2="14"/><line x1="10" x2="14" y1="8" y2="8"/><line x1="18" x2="22" y1="16" y2="16"/>',
  max:'<path d="M8 3H5a2 2 0 0 0-2 2v3"/><path d="M21 8V5a2 2 0 0 0-2-2h-3"/><path d="M3 16v3a2 2 0 0 0 2 2h3"/><path d="M16 21h3a2 2 0 0 0 2-2v-3"/>',
  bag:'<path d="M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4Z"/><path d="M3 6h18"/><path d="M16 10a4 4 0 0 1-8 0"/>',
  bookmark:'<path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/>',
  grip:'<circle cx="9" cy="6" r="1"/><circle cx="15" cy="6" r="1"/><circle cx="9" cy="12" r="1"/><circle cx="15" cy="12" r="1"/><circle cx="9" cy="18" r="1"/><circle cx="15" cy="18" r="1"/>',
  info:'<circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/>',
  ext:'<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>',
  refresh:'<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>',
  lock:'<rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>'
};
const ic = (n, s = 16, cls = '') => `<svg class="ic ${cls}" width="${s}" height="${s}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${P[n]}</svg>`;
const ib = (n, s = 16, cls = '', label = '') => `<span class="ib ${cls}" role="img" aria-label="${label || n}">${ic(n, s)}</span>`;
const cv = (h, size, cls = '') => `<div class="cv ${cls}" style="--h:${h};${size ? `width:${size}px;height:${size}px` : ''}"></div>`;
const disk = (s = '', n = 'play') => `<span class="pd ${s}">${ic(n, 16, 'fill')}</span>`;

const ART = ['Luna MarÃ©s', 'Coral Vento', 'Os FarÃ³is', 'Beatriz Ãmbar', 'Quarteto Sul', 'Nina Orvalho', 'DJ Cobalto', 'Helena Ruas'];
const ALB = ['Noite Azul', 'MarÃ© Alta', 'Cidade em Chamas', 'VerÃ£o Eterno', 'Fio de Prata', 'Casa de Vidro', 'Rio Acima', 'Horizonte'];
const TRK = ['MarÃ© Alta', 'Fio de Prata', 'Casa de Vidro', 'Luz de Janeiro', 'Rio Acima', 'Ponte Velha', 'Vento Norte', 'Segunda Pele', 'Cais do Porto', 'Sol de Inverno', 'Antes do Fim', 'Cidade em Chamas'];
const DUR = ['3:48', '4:12', '2:57', '3:31', '5:06', '3:19', '4:44', '3:02', '3:58', '4:27', '2:49', '3:36'];
const h = i => (i * 47 + 190) % 360;
const NOW = { t: 'MarÃ© Alta', a: 'Luna MarÃ©s', al: 'Noite Azul', h: 190 };

const tracks = (n, o = {}) => Array.from({ length: n }, (_, i) => ({
  n: i + 1, t: TRK[(i + (o.off || 0)) % TRK.length], a: ART[(i + (o.aoff || 0)) % ART.length], al: ALB[(i + (o.off || 0)) % ALB.length], d: DUR[(i + (o.off || 0)) % DUR.length], h: h(i + (o.off || 0)), e: i === 2 || i === 6
}));

const table = (rows, o = {}) => `<div class="tbl"><div class="th"><span>#</span><span>TÃ­tulo</span><span>${o.mid1 || 'Artista'}</span><span>${o.mid2 || 'Ãlbum'}</span><span class="r">DuraÃ§Ã£o</span></div>${rows.map((r, i) => `
<div class="tw ${o.sel === i ? 'sel' : ''}"><span class="nn">${o.play === i ? '<span class="eqb"><i></i><i></i><i></i></span>' : r.n}</span>
<span class="ti">${o.noCover ? '' : cv(r.h, 40)}<div><b class="${o.play === i ? 'pl-n' : ''}">${r.t}${r.e ? '<span class="E" title="ExplÃ­cito">E</span>' : ''}</b></div></span>
<span class="c">${r.a}</span><span class="c">${r.al}</span><span class="du">${r.d}</span></div>`).join('')}</div>`;

const top5 = rows => `<div class="tbl">${rows.map(r => `<div class="tw t5"><span class="ti">${cv(r.h, 44)}<div><b>${r.t}${r.e ? '<span class="E">E</span>' : ''}</b><span class="sub">${r.al}</span></div></span><span class="du">${r.d}</span></div>`).join('')}</div>`;

const card = (title, sub, hue, k = '') => `<div class="card ${k}">${cv(hue, 0, k === 'ctr' ? 'round' : '')}<b>${title}</b><s>${sub}</s></div>`;
const cardPB = (title, sub, hue, k = '') => `<div class="card ${k}"><div style="position:relative">${cv(hue, 0, k.includes('ctr') ? 'round' : '')}<span class="pb">${disk()}</span></div><b>${title}</b><s>${sub}</s></div>`;
const grid = (n, cols, fn, gap = 20) => `<div class="g" style="grid-template-columns:repeat(${cols},minmax(0,1fr));gap:${gap}px">${Array.from({ length: n }, (_, i) => fn(i)).join('')}</div>`;
const shelf = (title, inner, o = {}) => `<section><div class="sh"><div><div class="h2">${title}</div>${o.sub ? `<div class="sub">${o.sub}</div>` : ''}</div><span class="va">Ver tudo</span><span class="ar">${ib('chevL', 14, '', 'Anterior')}${ib('chevR', 14, '', 'PrÃ³ximo')}</span></div>${inner}</section>`;
const cards = (n, cols, k = '', off = 0) => grid(n, cols, i => cardPB(k === 'ctr' ? ART[(i + off) % 8] : ALB[(i + off) % 8], k === 'ctr' ? 'Artista' : ART[(i + off) % 8], h(i + off), k));
const tabs = (arr, on) => `<div class="tabs">${arr.map((t, i) => `<a class="${i === on ? 'on' : ''}">${t}</a>`).join('')}</div>`;
const pills = (arr, on) => `<div class="pills">${arr.map((t, i) => `<span class="pill ${i === on ? 'on' : ''}">${t}</span>`).join('')}</div>`;
const quality = (t, txt) => `<span class="qb ${t}">${txt}</span>`;
const sw = on => `<span class="sw ${on ? 'on' : ''}" role="switch" aria-checked="${!!on}"></span>`;
const seg = (arr, on) => `<span class="seg">${arr.map((t, i) => `<a class="${i === on ? 'on' : ''}">${t}</a>`).join('')}</span>`;
const cmb = t => `<span class="cmb">${t}${ic('chevD', 14)}</span>`;
const slider = (p, w = 200) => `<span class="slider" style="--p:${p}%;width:${w}px"><i style="width:${p}%"></i></span>`;
const skeletonRows = n => Array.from({ length: n }, () => `<div class="skel" style="height:56px;margin-bottom:8px"></div>`).join('');
const skeletonGrid = (n, cols) => grid(n, cols, () => `<div><div class="skel" style="aspect-ratio:1;margin-bottom:8px"></div><div class="skel" style="height:14px;width:70%;margin-bottom:6px"></div><div class="skel" style="height:12px;width:40%"></div></div>`);
const errRow = txt => `<div class="errc">${ib('alert', 24)}<div><b>${txt}</b><span>Verifique a conexÃ£o e tente de novo.</span></div><span class="btn">Tentar de novo</span></div>`;
const emptyState = (icon, title, txt, btn) => `<div class="empty">${ib(icon, 44)}<b>${title}</b><span>${txt}</span>${btn ? `<span class="btn pri">${btn}</span>` : ''}</div>`;
const pageHead = (title, extra = '') => `<div style="display:flex;align-items:center;gap:12px"><div class="h1">${title}</div>${ib('more', 16, '', 'OpÃ§Ãµes')}${extra}</div>`;
const filter = txt => `<div class="field">${ic('search', 14)}<span>${txt}</span></div>`;

const PLS = [['MÃºsicas Curtidas', 'Playlist Â· 248 faixas', 190, 1], ['Mix DiÃ¡rio 1', 'Mix Â· Luna MarÃ©s e mais', 60], ['Noite Azul', 'Ãlbum Â· Luna MarÃ©s', 200], ['Treino', 'Pasta Â· 3 playlists', 20, 0, 'folder'], ['Descobertas da Semana', 'Playlist Â· 30 faixas', 300], ['Viagem de Carro', 'Playlist Â· 54 faixas', 120], ['Foco Profundo', 'Playlist Â· 41 faixas', 250], ['RÃ¡dio: Coral Vento', 'RÃ¡dio', 330]];

const rail = o => {
  const nav = (id, icon, label, extra = '') => `<div class="nv ${o.nav === id ? 'on' : ''}" data-go="${id === 'home' ? 'home-foryou' : id === 'explore' ? 'explore' : id === 'collection' ? 'lib-tracks' : ''}" tabindex="0">${ic(icon, 18)}<span>${label}</span>${extra}</div>`;
  const colRows = o.colRows ? ['Mixes e rÃ¡dio', 'Playlists', 'Ãlbuns', 'Faixas', 'VÃ­deos', 'Perfis', 'Compras', 'Salvar para depois', 'Baixados'] : [];
  return `<aside class="rail"><div class="brand"><i></i><b>talune</b></div>
<div class="nv-wrap">${nav('home', 'home', 'MÃºsica')}${nav('explore', 'compass', 'Explorar')}${nav('feed', 'rss', 'Feed')}${nav('upload', 'upload', 'Upload')}${nav('collection', 'library', 'ColeÃ§Ã£o', ic('chevR', 14, 'chev'))}
${colRows.map((r, i) => `<div class="nv subnv ${o.colSel === i ? 'on' : ''}">${r}</div>`).join('')}</div>
<div class="rh"><b>Todas as playlists</b>${ib('plus', 16, '', 'Criar')}${ib('sort', 16, 'hide', 'Ordenar')}</div>
<div class="pls">${PLS.map((p, i) => `<div class="pl ${o.pl === i ? 'on' : ''}">${p[4] ? `<span class="ib" style="width:52px;height:52px;background:var(--raised);border-radius:4px">${ic('folder', 20)}</span>` : cv(p[2], 52)}<div class="tx"><b>${p[0]}</b><s>${p[1]}</s></div></div>`).join('')}</div>
<div class="rfoot"><div class="nv">${ic('sliders', 18)}<span>ConfiguraÃ§Ãµes</span></div><div class="conn"><i></i>Conectado</div></div></aside>`;
};

const topbar = o => {
  const s = o.search;
  const field = s ? `<div class="search f" style="max-width:${s.w || 400}px">${ic('search', 14)}${s.q ? `<em>${s.q}</em><span class="caret"></span>` : '<span style="color:var(--t2)">Buscar</span>'}</div>` : `<div class="search">${ic('search', 14)}<span>Buscar mÃºsicas, Ã¡lbuns, artistas</span></div>`;
  return `<div class="top"><div class="arrows">${ib('chevL', 16, '', 'Voltar')}${ib('chevR', 16, 'dis', 'AvanÃ§ar')}</div>${field}<div class="tr">${o.activity ? `<span class="bdg"><span class="spin"></span>Sincronizando</span>` : ''}${o.update ? `<span class="bdg">${ic('dl', 12)}AtualizaÃ§Ã£o</span>` : ''}<span class="av" tabindex="0">GM</span></div></div>`;
};

const player = o => {
  if (o.empty) return `<div class="player dim"><div class="pl-l">${cv(0, 52, 'ph')}<div class="tx"><b style="color:var(--t3)">Nada tocando</b></div></div><div class="pl-c"><div class="btns">${ib('shuffle')}${ib('prev', 20, 'big')}${disk()}${ib('next', 20, 'big')}${ib('repeat')}</div><div class="seek"><span class="mono">0:00</span><div class="bar" style="--p:0%"></div><span class="mono">0:00</span></div></div><div class="pl-r"></div></div>`;
  const src = o.src || `Ãlbum: ${NOW.al}`;
  return `<div class="player ${o.tp ? 'tp' : ''}"><div class="pl-l">${cv(NOW.h, 52)}<div class="tx"><b>${NOW.t}</b><s>${NOW.a}</s><span class="src">${ic('disc', 12)}${src}</span></div>${ib('heart', 16, o.liked ? 'act' : '', 'Curtir')}${ib('more', 16, '', 'Mais')}</div>
<div class="pl-c"><div class="btns">${ib('shuffle', 16, o.shuf ? 'act' : '', 'Embaralhar')}${ib('prev', 20, 'big', 'Anterior')}${disk('', 'pause')}${ib('next', 20, 'big', 'PrÃ³xima')}${ib('repeat', 16, '', 'Repetir')}</div>
<div class="seek"><span class="mono">1:24</span><div class="bar" style="--p:37%"><i style="width:37%"></i></div><span class="mono">3:48</span></div></div>
<div class="pl-r">${ib('mic', 16, o.lyrics ? 'act' : '', 'Letras')}${ib('queue', 16, o.queue ? 'act' : '', 'Fila')}${ib('device', 16, o.dev ? 'act' : '', 'SaÃ­da')}${ib('vol', 16, '', 'Volume')}${quality('lo', '24-BIT 96KHZ FLAC')}</div></div>`;
};

const shell = (o, content, over = '') => `<div class="app ${o.rail === 'mini' ? 'mini' : ''}">${rail(o)}<div class="main">${topbar(o)}${o.banner || ''}<div class="page">${content}</div></div>${player(o)}${over}</div>`;

const homeBase = (extra = '') => `<div class="col">${tabs(['Para vocÃª', 'SeleÃ§Ãµes dos Editores', 'Uploads'], 0)}${extra}</div>`;

const homeForYou = () => `<div class="col">${tabs(['Para vocÃª', 'SeleÃ§Ãµes dos Editores', 'Uploads'], 0)}
${grid(6, 3, i => `<div class="tile">${cv(h(i), 60)}<span>${['MÃºsicas Curtidas', 'Mix DiÃ¡rio 1', 'RÃ¡dio: Luna MarÃ©s', 'Descobertas da Semana', 'Noite Azul', 'Treino'][i]}</span><span class="pb">${disk('s')}</span></div>`, 16)}
${shelf('Feito para vocÃª', cards(5, 5, '', 1), { sub: 'Mixes atualizados todo dia' })}
${shelf('Tocadas recentemente', cards(5, 5, '', 3))}
${shelf('Seus artistas favoritos', cards(5, 5, 'ctr', 0))}
${shelf('Mais tocadas', grid(9, 3, i => `<div class="crow">${cv(h(i), 56)}<div class="tx"><b>${TRK[i]}</b><s>${ART[i % 8]}</s></div>${ib('more', 16, '', 'Mais')}</div>`, 32).replace('gap:32px', 'gap:0 32px'))}
${shelf('Recomendados', cards(5, 5, '', 5))}</div>`;

const feat = (t, s, hu) => `<div class="feat"><div class="cv" style="--h:${hu}"></div><div><span class="eyebrow">${s}</span><b>${t}</b></div></div>`;

const homeStaff = () => `<div class="col">${tabs(['Para vocÃª', 'SeleÃ§Ãµes dos Editores', 'Uploads'], 1)}
${shelf('Em destaque', grid(4, 4, i => feat(['Os discos do mÃªs', 'Guia de jazz', 'Noite de vinil', 'Novos nomes do rock'][i], ['Editorial', 'SeleÃ§Ã£o', 'Assista', 'Editorial'][i], h(i * 3 + 1)), 16))}
${shelf('SeleÃ§Ã£o dos editores', grid(9, 3, i => `<div class="crow">${cv(h(i + 2), 56)}<div class="tx"><b>${TRK[(i + 3) % 12]}</b><s>${ART[(i + 2) % 8]}</s></div>${ib('more', 16, '', 'Mais')}</div>`, 0).replace('gap:0px', 'gap:0 32px'))}
${shelf('Ãlbuns da semana', cards(5, 5, '', 2))}</div>`;

const homeUploads = () => `<div class="col">${tabs(['Para vocÃª', 'SeleÃ§Ãµes dos Editores', 'Uploads'], 2)}
${shelf('Enviados por artistas', grid(5, 5, i => `<div class="card">${cv(h(i + 4))}<b>${ALB[(i + 4) % 8]}</b><s>${ART[i % 8]} Â· Upload</s></div>`))}
${shelf('Novos uploads', cards(5, 5, '', 1))}</div>`;

const explore = (title = 'Explorar') => `<div class="col" style="gap:24px"><div class="h1">${title}</div>
<div class="g" style="grid-template-columns:repeat(3,1fr);gap:12px">${[['Novidades', 'disc'], ['Top', 'music'], ['VÃ­deos', 'video'], ['Hi-Res', 'vol'], ['ConteÃºdo limpo', 'check'], ['RÃ¡dio', 'radio']].map(l => `<div class="lnk">${ib(l[1], 18)}${l[0]}</div>`).join('')}</div>
<div><div class="h2" style="margin-bottom:12px">GÃªneros</div><div class="g" style="grid-template-columns:repeat(5,1fr);gap:20px 20px">${['Pop', 'Rock', 'Hip-Hop', 'EletrÃ´nica', 'MPB', 'Jazz', 'ClÃ¡ssica', 'Soul', 'Folk', 'Reggae'].map(x => `<div class="cloud">${x}</div>`).join('')}</div></div>
<div><div class="h2" style="margin-bottom:12px">Humores e atividades</div><div class="g" style="grid-template-columns:repeat(5,1fr);gap:20px 20px">${['Relaxar', 'Foco', 'Treino', 'Festa', 'Noite', 'Viagem', 'CafÃ©', 'Dormir', 'Romance', 'Energia'].map(x => `<div class="cloud">${x}</div>`).join('')}</div></div>
<div><div class="h2" style="margin-bottom:12px">DÃ©cadas</div><div class="g" style="grid-template-columns:repeat(5,1fr);gap:20px 20px">${['Anos 60', 'Anos 70', 'Anos 80', 'Anos 90', 'Anos 2000'].map(x => `<div class="cloud">${x}</div>`).join('')}</div></div>
${shelf('Destaques editoriais', grid(3, 3, i => feat(['Guia do verÃ£o', 'Os clÃ¡ssicos de sempre', 'Assista: ao vivo'][i], ['Editorial', 'SeleÃ§Ã£o', 'Watch'][i], h(i + 5)).replace('aspect-ratio:400/550', ''), 16).replace(/class="feat"/g, 'class="feat" style="aspect-ratio:16/9"'))}
${shelf('Novos Ã¡lbuns', cards(5, 5, '', 0))}
${shelf('Faixas em alta', `<div style="margin-top:-4px">${table(tracks(5), { sel: -1 })}</div>`)}</div>`;

const exploreGenre = () => `<div class="col" style="gap:24px"><div class="h1">Rock</div>${pills(['Tudo', 'ClÃ¡ssicos', 'Indie', 'Alternativo', 'Pesado'], 0)}
${shelf('Ãlbuns essenciais', cards(5, 5, '', 2))}${shelf('Artistas', cards(5, 5, 'ctr', 1))}${shelf('Faixas populares', table(tracks(5, { off: 2 }), {}))}${shelf('VÃ­deos', grid(4, 4, i => `<div class="card v">${cv(h(i + 6))}<b>${TRK[i + 3]}</b><s>${ART[i]}</s></div>`))}</div>`;

const exploreData = () => `<div class="col" style="gap:24px"><div style="display:flex;gap:12px;align-items:center">${ib('chevL', 16, '', 'Voltar')}<div class="h1">Novidades Â· Ãlbuns</div></div>${grid(15, 5, i => cardPB(ALB[i % 8], ART[(i + 2) % 8], h(i)))}<div style="text-align:center"><span class="btn">Carregar mais</span></div></div>`;

const recents = () => `<div class="col" style="gap:12px"><div style="display:flex;align-items:center"><div class="h2" style="flex:1">Buscas recentes</div><span class="va sub" style="letter-spacing:.12em;text-transform:uppercase;cursor:pointer">Limpar</span></div>
${[['Luna MarÃ©s', 'Artista', 1], ['Noite Azul', 'Ãlbum Â· Luna MarÃ©s', 0], ['Mix DiÃ¡rio 1', 'Mix', 0], ['Coral Vento', 'Artista', 1], ['MarÃ© Alta', 'Faixa Â· Luna MarÃ©s', 0], ['Descobertas da Semana', 'Playlist', 0]].map((r, i) => `<div class="crow">${cv(h(i), 64, r[2] ? 'round' : '')}<div class="tx"><b style="font-size:16px">${r[0]}</b><s>${r[1]}</s></div>${ib('x', 14, '', 'Remover')}</div>`).join('')}</div>`;

const dropdown = () => `<div class="pop" style="left:340px;top:73px;width:460px;padding:8px;z-index:70">
<div style="display:flex;align-items:center;height:40px;padding:0 8px"><b style="flex:1;font-size:12px;letter-spacing:.12em;text-transform:uppercase;color:var(--t2);font-weight:500">Recentes</b><span class="sub">Limpar</span></div>
<div class="crow" style="height:56px">${cv(190, 40, 'round')}<div class="tx"><b>luna marÃ©s</b><s>Artista</s></div></div>
<div class="crow" style="height:56px">${ib('search', 16)}<div class="tx"><b>luna marÃ©s ao vivo</b></div></div>
<div class="crow" style="height:56px">${ib('search', 16)}<div class="tx"><b>luna marÃ©s noite azul</b></div></div>
<div style="height:1px;background:var(--border);margin:4px 0"></div>
<div class="crow" style="background:var(--sel)">${cv(190, 56, 'round')}<div class="tx"><b>Luna MarÃ©s</b><s>Artista</s></div></div>
<div class="crow">${cv(200, 56)}<div class="tx"><b>Noite Azul</b><s>Ãlbum Â· Luna MarÃ©s Â· 2024</s></div></div>
<div class="crow">${cv(h(3), 56)}<div class="tx"><b>MarÃ© Alta</b><s>Faixa Â· Luna MarÃ©s</s></div></div></div>`;

const resRow = (t, kind, by, meta, hu, o = {}) => `<div class="crow">${cv(hu, 56, o.round ? 'round' : '')}<div class="tx"><b>${t}${o.e ? '<span class="E">E</span>' : ''}</b><s>${kind}${by ? ' Â· ' + by : ''}${meta ? ' Â· ' + meta : ''}</s></div>${ib('more', 16, '', 'Mais')}</div>`;
const searchPage = (filterIdx, body) => `<div class="col" style="gap:16px">${pills(['Top resultados', 'Perfis', 'MÃºsicas', 'Ãlbuns', 'Playlists', 'Uploads', 'VÃ­deos'], filterIdx)}<div style="height:1px;background:var(--border);margin:8px 0 0"></div>${body}</div>`;
const searchTop = () => searchPage(0, `<div class="sub">VocÃª quis dizer: <b style="color:var(--accent)">luna marÃ©s</b></div>
<div>${resRow('Luna MarÃ©s', 'Artista', '', '', 190, { round: 1 })}${resRow('Noite Azul', 'Ãlbum', 'Luna MarÃ©s', '2024', 200)}${resRow('MarÃ© Alta', 'Faixa', 'Luna MarÃ©s', '3:48', 190, { e: 1 })}${resRow('Fio de Prata', 'Faixa', 'Luna MarÃ©s', '4:12', 230)}${resRow('Luna MarÃ©s: Essencial', 'Playlist', 'Talune', '50 faixas', 140)}${resRow('MarÃ© Alta (ao vivo)', 'VÃ­deo', 'Luna MarÃ©s', '2023', 80)}${resRow('Casa de Vidro', 'Faixa', 'Luna MarÃ©s', '2:57', 300)}${resRow('Rio Acima', 'Ãlbum', 'Luna MarÃ©s', '2022', 60)}</div>`);
const searchSongs = () => searchPage(2, table(tracks(9, { aoff: 0 }).map(r => ({ ...r, a: 'Luna MarÃ©s' })), {}));
const searchAlbums = () => searchPage(3, grid(10, 5, i => cardPB(ALB[i % 8], 'Luna MarÃ©s Â· ' + (2024 - i % 5), h(i))));
const searchVideos = () => searchPage(6, grid(8, 4, i => `<div class="card v"><div style="position:relative">${cv(h(i + 3))}<span class="pb">${disk()}</span></div><b>${TRK[i]} (ao vivo)</b><s>Luna MarÃ©s</s></div>`));
const searchNone = () => searchPage(0, emptyState('search', 'Nenhum resultado para â€œxqzvwâ€', 'Verifique a grafia ou tente menos palavras.'));
const searchLoad = () => searchPage(0, skeletonRows(6));
const searchErr = () => searchPage(0, `<div style="padding:40px 0">${errRow('NÃ£o foi possÃ­vel buscar')}</div>`);

const libGrid = (title, n, fn, cols = 5, filterTxt, extra = '') => `<div class="col" style="gap:24px">${pageHead(title, extra)}${filterTxt ? filter(filterTxt) : ''}${grid(n, cols, fn)}</div>`;
const libPlaylists = () => libGrid('Playlists', 10, i => cardPB(['Descobertas da Semana', 'Viagem de Carro', 'Foco Profundo', 'Treino pesado', 'Domingo de chuva'][i % 5], `${20 + i * 3} faixas`, h(i + 2)), 5, 'Filtrar playlists', `<span style="flex:1"></span><span class="pill">${ic('plus', 14)}Criar playlist</span>`);
const libAlbums = () => libGrid('Ãlbuns', 10, i => cardPB(ALB[i % 8], ART[i % 8] + ' Â· ' + (2024 - i % 6), h(i)), 5, 'Filtrar Ã¡lbuns');
const libMixes = () => libGrid('Mixes e rÃ¡dio', 8, i => cardPB(i % 2 ? 'RÃ¡dio: ' + ART[i % 8] : 'Mix DiÃ¡rio ' + (i + 1), 'Mix Â· ' + ART[i % 8] + ' e mais', h(i + 3)), 5);
const libProfiles = () => libGrid('Perfis', 10, i => cardPB(ART[i % 8], 'Artista', h(i), 'ctr'), 5, 'Filtrar perfis');
const libVideos = () => libGrid('VÃ­deos', 8, i => `<div class="card v"><div style="position:relative">${cv(h(i + 1))}<span class="pb">${disk()}</span></div><b>${TRK[i]} (clipe)</b><s>${ART[i % 8]}</s></div>`, 4);
const libUploads = () => `<div class="col" style="gap:24px"><div style="display:flex;align-items:center;gap:12px"><div class="h1" style="flex:1">Uploads</div><span class="pill w">${ic('plus', 14)}Upload</span></div>${grid(10, 5, i => `<div class="card">${cv(h(i + 8))}<b>${ALB[i % 8]}</b><s>${ART[i % 8]}</s><s>PÃºblico Â· ${8 + i} faixas</s></div>`)}</div>`;
const libSave = () => `<div class="col" style="gap:24px">${pageHead('Salvar para depois')}${pills(['Tudo', 'Ãlbuns', 'Faixas', 'Artistas', 'Playlists', 'VÃ­deos'], 0)}${grid(10, 5, i => cardPB(ALB[i % 8], ['Ãlbum', 'Playlist', 'Artista'][i % 3] + ' Â· ' + ART[i % 8], h(i + 2)))}</div>`;
const libPurchases = () => `<div class="col" style="gap:24px">${pageHead('Compras')}${tabs(['Ãlbuns', 'Faixas'], 0)}${emptyState('bag', 'Nenhuma compra', 'Descubra mÃºsicas enviadas direto pelos artistas.', 'Ver Uploads')}</div>`;
const libDownloaded = () => `<div class="col" style="gap:32px">${pageHead('Baixados')}
<div><div class="h2" style="margin-bottom:8px">Fila de downloads</div>${[['Rio Acima', 62], ['Horizonte', 18], ['Casa de Vidro', 0]].map((r, i) => `<div class="crow" style="height:56px">${cv(h(i + 4), 40)}<div class="tx"><b>${r[0]}</b><s>${r[1] ? 'Baixandoâ€¦' : 'Na fila'}</s></div><div class="prog"><i style="width:${r[1]}%"></i></div>${ib('x', 14, '', 'Cancelar')}</div>`).join('')}</div>
${shelf('ColeÃ§Ãµes baixadas', cards(5, 5, '', 0))}
<div><div class="h2" style="margin-bottom:8px">Faixas baixadas</div>${table(tracks(6), {})}</div></div>`;
const libOffline = () => `<div class="col" style="gap:24px">${pageHead('Baixados')}${emptyState('wifioff', 'VocÃª estÃ¡ offline', 'SÃ³ os seus downloads estÃ£o disponÃ­veis.')}</div>`;
const libEmpty = () => `<div class="col" style="gap:24px">${pageHead('Ãlbuns')}${emptyState('disc', 'Nenhum Ã¡lbum salvo', 'Ãlbuns salvos aparecem aqui.')}</div>`;

const heroBlock = (kind, title, by, meta, hu, extra = '') => `<div class="hero">${cv(hu, 240)}<div class="info"><span class="eyebrow">${kind}</span><h1>${title}</h1><div class="by">${by}</div><div class="eyebrow" style="display:flex;gap:12px;align-items:center">${meta}</div>${extra}</div></div>`;
const actions = (items, o = {}) => `<div class="acts">${disk('', 'play').replace('class="pd "', 'class="pd" style="width:56px;height:56px"')}<span class="btn">${ic('shuffle', 16)}Embaralhar</span>${items.map(x => `<span class="btn ${x[2] || ''}">${ic(x[0], 16)}${x[1]}</span>`).join('')}${ib('more', 20, '', 'Mais')}</div>`;
const detailPlaylist = () => `<div class="tint" style="--h:190"><div class="col" style="gap:0">${heroBlock('Playlist', 'Descobertas da Semana', `<span class="av" style="width:24px;height:24px;font-size:10px">GM</span><b>Gus Munix</b><span>Â· Adicionar colaborador</span>`, '30 FAIXAS (1:52:22) ' + quality('lo', 'Lossless'), 190)}
${actions([['plus', 'Adicionar'], ['share', 'Compartilhar'], ['dl', 'Baixar']])}<div style="margin-bottom:12px">${filter('Filtrar faixas')}</div>${table(tracks(10), { play: 2 })}</div></div>`;
const detailAlbum = () => `<div class="tint" style="--h:200"><div class="col" style="gap:0">${heroBlock('Ãlbum', 'Noite Azul', `${cv(190, 24, 'round')}<b>Luna MarÃ©s</b><span>Â· 2024</span>`, '12 FAIXAS (42:18) ' + quality('mx', 'MAX Â· 24-BIT 192KHZ'), 200)}
${actions([['plus', 'Adicionar'], ['info', 'CrÃ©ditos'], ['share', 'Compartilhar'], ['dl', 'Baixar']])}${table(tracks(8).map(r => ({ ...r, a: 'Luna MarÃ©s', al: 'Noite Azul' })), { play: 0 })}
<div style="margin-top:40px">${shelf('Mais de Luna MarÃ©s', cards(5, 5, '', 1))}</div></div></div>`;
const detailCredits = () => `<div class="col" style="gap:24px"><div style="display:flex;gap:12px;align-items:center">${cv(200, 56)}<div><div class="h1">Noite Azul</div><div class="sub">Luna MarÃ©s Â· CrÃ©ditos</div></div></div>${tabs(['CrÃ©ditos', 'Info'], 0)}
<div class="g" style="grid-template-columns:repeat(2,1fr);gap:16px">${tracks(6).map(r => `<div class="cc"><b>${r.n}. ${r.t}</b><span>Luna MarÃ©s Â· Vocal, ComposiÃ§Ã£o</span><span>Caio BrandÃ£o Â· Produtor, Baixo</span><span>EstÃºdio FarÃ³is Â· Mixagem</span></div>`).join('')}</div>
<div class="cc"><b>CrÃ©ditos adicionais</b><span>MasterizaÃ§Ã£o: Rua Sul Mastering Â· Arte: Coletivo Azul</span><span>â„— 2024 Gravadora Exemplo</span></div></div>`;
const detailArtist = () => `<div class="col" style="gap:40px"><div class="banner2">${cv(190, 0)}<div><span class="eyebrow">Artista</span><h1>Luna MarÃ©s</h1><div class="sub" style="margin-top:8px;font-size:14px">1,2 mi seguidores</div></div></div>
<div class="acts" style="margin:-16px 0 0">${disk().replace('class="pd "', 'class="pd" style="width:56px;height:56px"')}<span class="btn">${ic('shuffle', 16)}Embaralhar</span><span class="btn acc">${ic('check', 16)}Seguindo</span><span class="btn">${ic('radio', 16)}RÃ¡dio do artista</span>${ib('share', 18, '', 'Compartilhar')}${ib('more', 20, '', 'Mais')}</div>
<section><div class="sh"><div class="h2">Top faixas</div><span class="va">Ver tudo</span></div>${top5(tracks(5))}</section>
<section><div class="sh"><div class="h2">Discografia</div></div>${pills(['Ãlbuns', 'EPs e singles', 'CompilaÃ§Ãµes', 'Aparece em'], 0)}<div style="height:16px"></div>${cards(5, 5, '', 0)}</section>
${shelf('Playlists', cards(5, 5, '', 4))}${shelf('VÃ­deos', grid(4, 4, i => `<div class="card v">${cv(h(i + 2))}<b>${TRK[i]} (clipe)</b><s>Luna MarÃ©s</s></div>`))}
${shelf('Artistas semelhantes', cards(5, 5, 'ctr', 1))}
<section><div class="sh"><div class="h2">Sobre</div><span class="va">Biografia</span></div><div class="cc" style="max-width:720px"><span>Luna MarÃ©s Ã© uma cantora e compositora que mistura MPB e eletrÃ´nica. Texto de exemplo.</span></div></section></div>`;
const detailMix = () => `<div class="tint" style="--h:60"><div class="col" style="gap:0">${heroBlock('Mix', 'Mix DiÃ¡rio 1', `<b>Feito para vocÃª</b><span>Â· Luna MarÃ©s, Coral Vento e mais</span>`, '40 FAIXAS', 60)}${actions([['plus', 'Adicionar'], ['share', 'Compartilhar'], ['refresh', 'Atualizar']])}${table(tracks(8, { off: 3 }), {})}</div></div>`;
const detailRadio = () => `<div class="tint" style="--h:330"><div class="col" style="gap:0">${heroBlock('RÃ¡dio', 'RÃ¡dio: Coral Vento', `<span>Baseada em</span><b style="text-decoration:underline">Coral Vento</b>`, 'RÃDIO', 330)}${actions([['bookmark', 'Salvar como playlist'], ['refresh', 'Atualizar'], ['share', 'Compartilhar']])}${table(tracks(8, { off: 4, aoff: 1 }), {})}</div></div>`;
const detailProfile = () => `<div class="col" style="gap:32px"><div class="hero" style="padding-top:13px">${cv(h(4), 240, 'round')}<div class="info"><span class="eyebrow">Perfil</span><h1>Gus Munix</h1><div class="by"><b>128</b> seguidores Â· <b>64</b> seguindo</div><span class="pill" style="width:max-content">Minha atividade</span></div></div>${shelf('Playlists pÃºblicas', cards(5, 5, '', 2))}</div>`;
const detailVideo = () => `<div class="col" style="gap:24px">${pageHead('VÃ­deos')}${grid(8, 4, i => `<div class="card v"><div style="position:relative">${cv(h(i + 1))}<span class="pb">${disk()}</span></div><b>${TRK[i]} (clipe)</b><s>${ART[i % 8]}</s></div>`)}</div>`;

const menuItem = (icn, t, o = {}) => `<div class="mi ${o.h ? 'h' : ''} ${o.dg ? 'dg' : ''}">${icn ? ic(icn, 16) : '<span style="width:16px"></span>'}${t}${o.chev ? ic('chevR', 14, 'chev') : ''}${o.nw ? '<span class="nw">NOVO</span>' : ''}</div>`;
const menuHead = (hu, t, s, round) => `<div class="mh">${cv(hu, 38, round ? 'round' : '')}<div><b>${t}</b><s>${s}</s></div></div>`;
const trackMenu = (x, y, hi) => `<div class="pop menu" style="left:${x}px;top:${y}px">${menuHead(190, 'Casa de Vidro', 'Luna MarÃ©s')}
${menuItem('next', 'Tocar a seguir')}${menuItem('queue', 'Adicionar Ã  fila')}${menuItem('plus', 'Adicionar Ã  playlist', { chev: 1, h: hi })}${menuItem('trash', 'Remover da playlist')}${menuItem('heart', 'Adicionar Ã  coleÃ§Ã£o')}${menuItem('bookmark', 'Salvar para depois')}<div class="msep"></div>${menuItem('radio', 'Ir para o rÃ¡dio da faixa')}${menuItem('disc', 'Ir para o Ã¡lbum')}${menuItem('info', 'CrÃ©ditos')}${menuItem('user', 'Ir para o artista')}${menuItem('share', 'Compartilhar', { chev: 1 })}${menuItem('dl', 'Baixar')}</div>`;
const addPlMenu = (x, y) => `<div class="pop menu" style="left:${x}px;top:${y}px">${menuItem('plus', 'Criar nova playlist', { h: 1 })}${menuItem('list', 'Mostrar todas as playlists')}<div class="msep"></div><div class="eyebrow" style="padding:8px">Recentes</div>${PLS.slice(1, 6).filter(p => !p[4]).map(p => `<div class="mi">${cv(p[2], 28)}${p[0]}</div>`).join('')}</div>`;
const shareMenu = (x, y) => `<div class="pop menu" style="left:${x}px;top:${y}px">${menuItem('link', 'Compartilhar com qualquer pessoa')}${menuItem('link', 'Copiar link da faixa')}${menuItem('ext', 'Abrir no navegador')}${menuItem('info', 'CÃ³digo de incorporaÃ§Ã£o')}</div>`;

const menusGallery = () => `<div class="col" style="gap:24px"><div class="h1">Menus de contexto</div><div class="sub">Um menu por entidade, largura 280, cabeÃ§alho com capa 38.</div>
<div style="display:flex;gap:24px;flex-wrap:wrap;align-items:flex-start">
<div class="menu pop" style="position:static">${menuHead(200, 'Noite Azul', 'Ãlbum Â· Luna MarÃ©s')}${menuItem('play', 'Tocar agora')}${menuItem('next', 'Tocar a seguir')}${menuItem('queue', 'Adicionar Ã  fila')}${menuItem('plus', 'Adicionar Ã  playlist', { chev: 1 })}${menuItem('heart', 'Adicionar Ã  coleÃ§Ã£o')}${menuItem('bookmark', 'Salvar para depois')}${menuItem('user', 'Ir para o artista')}${menuItem('share', 'Compartilhar', { chev: 1 })}${menuItem('dl', 'Baixar')}${menuItem('info', 'CrÃ©ditos')}</div>
<div class="menu pop" style="position:static">${menuHead(190, 'Descobertas da Semana', 'Playlist Â· Gus Munix')}${menuItem('play', 'Tocar agora')}${menuItem('shuffle', 'Embaralhar')}${menuItem('next', 'Tocar a seguir')}${menuItem('plus', 'Adicionar Ã  playlist', { chev: 1 })}${menuItem('folder', 'Mover para pasta', { chev: 1 })}${menuItem('bookmark', 'Salvar para depois')}${menuItem('sliders', 'Editar playlist')}${menuItem('user', 'Colaboradores', { nw: 1 })}${menuItem('share', 'Compartilhar', { chev: 1 })}${menuItem('dl', 'Baixar')}</div>
<div class="menu pop" style="position:static">${menuHead(190, 'Luna MarÃ©s', 'Artista', 1)}${menuItem('check', 'Deixar de seguir')}${menuItem('radio', 'RÃ¡dio do artista')}${menuItem('share', 'Compartilhar', { chev: 1 })}${menuItem('x', 'Bloquear artista', { dg: 1 })}</div>
<div class="menu pop" style="position:static">${menuHead(60, 'Mix DiÃ¡rio 1', 'Mix')}${menuItem('play', 'Tocar agora')}${menuItem('queue', 'Adicionar Ã  fila')}${menuItem('plus', 'Adicionar Ã  playlist', { chev: 1 })}${menuItem('share', 'Compartilhar', { chev: 1 })}</div></div></div>`;

const dlgShell = (inner, w = 480) => `<div class="scrim"><div class="dlg" style="width:${w}px">${inner}</div></div>`;
const dlgCreate = () => dlgShell(`<h3>Criar playlist${ib('x', 18, '', 'Fechar')}</h3>
<div style="display:flex;gap:16px">${cv(190, 120, 'r8')}<div style="flex:1;display:flex;flex-direction:column;gap:12px"><div class="lbl">Nome<div class="field big">Minha playlist nova</div></div><div class="lbl">DescriÃ§Ã£o<div class="field big" style="height:64px;align-items:flex-start;padding-top:10px;color:var(--t2)">Opcional</div></div></div></div>
<div class="sr" style="padding:0;border:0"><div class="tx"><b>PÃºblica</b><s>Qualquer pessoa com o link pode ouvir.</s></div>${sw(0)}</div>
<div class="ft"><span class="btn">Cancelar</span><span class="btn pri">Criar</span></div>`);
const dlgDelete = () => dlgShell(`<h3>Apagar playlist?${ib('x', 18, '', 'Fechar')}</h3><p>â€œDescobertas da Semanaâ€ serÃ¡ apagada da sua coleÃ§Ã£o. Essa aÃ§Ã£o nÃ£o pode ser desfeita.</p><div class="ft"><span class="btn">Cancelar</span><span class="btn danger">Apagar</span></div>`, 440);
const dlgDup = () => dlgShell(`<h3>Faixas duplicadas${ib('x', 18, '', 'Fechar')}</h3><p>2 faixas jÃ¡ estÃ£o nesta playlist.</p><div style="background:var(--raised);border-radius:8px;padding:8px 12px">${['MarÃ© Alta Â· posiÃ§Ã£o 3', 'Rio Acima Â· posiÃ§Ã£o 11'].map(x => `<div style="padding:6px 0">${x}</div>`).join('')}</div><div class="ft"><span class="btn">Pular duplicadas</span><span class="btn acc">Adicionar mesmo assim</span></div>`);
const dlgShortcuts = () => dlgShell(`<h3>Atalhos de teclado${ib('x', 18, '', 'Fechar')}</h3><div class="ksh">${[['Tocar/pausar', 'EspaÃ§o'], ['Faixa anterior/prÃ³xima', 'Ctrl â† â†’'], ['Volume Â±5', 'Ctrl â†‘ â†“'], ['AvanÃ§ar/voltar 10 s', 'Shift â† â†’'], ['Mudo', 'M'], ['Embaralhar', 'S'], ['Repetir', 'R'], ['Fila', 'Q'], ['Letras', 'L'], ['Curtir faixa atual', 'B'], ['Buscar', 'Ctrl F ou /'], ['Barra lateral', 'Ctrl B'], ['Voltar/avanÃ§ar', 'Alt â† â†’'], ['InÃ­cio', 'Ctrl H'], ['Faixas', 'Ctrl L'], ['ConfiguraÃ§Ãµes', 'Ctrl ,']].map(r => `<div><span>${r[0]}</span><kbd>${r[1]}</kbd></div>`).join('')}</div>`, 760);
const dlgBio = () => dlgShell(`<h3>Biografia${ib('x', 18, '', 'Fechar')}</h3><div style="display:flex;gap:16px">${cv(190, 96, 'round')}<div><b style="font-size:20px">Luna MarÃ©s</b><div class="sub">Fonte: texto de exemplo</div></div></div><p style="max-height:200px;overflow:hidden">Luna MarÃ©s comeÃ§ou a compor aos quinze anos em Salvador. Misturando MPB, eletrÃ´nica e poesia urbana, lanÃ§ou seu primeiro Ã¡lbum em 2018. Texto de exemplo sem relaÃ§Ã£o com artistas reais.</p>`, 560);
const dlgWhats = () => dlgShell(`<h3>Novidades${ib('x', 18, '', 'Fechar')}</h3>${['Equalizador paramÃ©trico com atÃ© 20 bandas', 'Modo compacto com letras', 'Rail colapsÃ¡vel com tooltips'].map(x => `<div style="display:flex;gap:12px;align-items:center">${ic('ok', 16)}${x}</div>`).join('')}`);
const dlgBlocked = () => dlgShell(`<h3>Bloqueados${ib('x', 18, '', 'Fechar')}</h3>${[['DJ Cobalto', 'Artista', 1], ['Segunda Pele', 'Faixa', 0]].map((r, i) => `<div class="crow">${cv(h(i + 4), 40, r[2] ? 'round' : '')}<div class="tx"><b>${r[0]}</b><s>${r[1]}</s></div><span class="btn">Desbloquear</span></div>`).join('')}`);
const dlgEmbed = () => dlgShell(`<h3>CÃ³digo de incorporaÃ§Ã£o${ib('x', 18, '', 'Fechar')}</h3><div class="crow" style="padding:0">${cv(190, 56)}<div class="tx"><b>MarÃ© Alta</b><s>Luna MarÃ©s Â· 3:48</s></div></div><div class="ta">&lt;iframe src="..." width="100%" height="120"&gt;&lt;/iframe&gt;</div><div class="ft"><span class="btn acc">Copiar cÃ³digo</span></div>`);
const dlgOrganize = () => dlgShell(`<h3>Organizar uploads${ib('x', 18, '', 'Fechar')}</h3><div class="up">${ib('upload', 32)}<div style="margin-top:8px">Solte os arquivos de Ã¡udio aqui</div></div>${tracks(3).map(r => `<div class="crow" style="height:48px">${ib('music', 16)}<div class="tx"><b>${r.t}.flac</b></div><span class="pill">Novo Ã¡lbum</span></div>`).join('')}<div class="ft"><span class="btn">Cancelar</span><span class="btn pri">Continuar</span></div>`, 570);
const toasts = () => `<div class="toasts"><div class="toast">${ic('ok', 18, 'ok')}Adicionada Ã  playlist Descobertas da Semana<span class="ac">Desfazer</span></div><div class="toast">${ic('ok', 18, 'ok')}Link copiado <span class="x">Ã—2</span></div><div class="toast">${ic('alert', 18, 'er')}NÃ£o foi possÃ­vel baixar â€œRio Acimaâ€<span class="ac">Tentar de novo</span></div></div>`;
const accountMenu = () => `<div class="pop menu" style="right:20px;top:60px;width:240px">${menuHead(4, 'Gus Munix', 'Plano HiFi Plus', 1)}${menuItem('user', 'Conta')}${menuItem('info', 'Ajuda')}${menuItem('ext', 'Termos de uso')}${menuItem('lock', 'Privacidade')}${menuItem('bag', 'Marketplace')}<div class="msep"></div><div class="mi" style="color:var(--accent)">${ic('sliders', 16)}ConfiguraÃ§Ãµes</div><div class="mi dg">${ic('x', 16)}Sair</div></div>`;
const collFlyout = () => `<div class="pop menu" style="left:232px;top:268px;width:190px;padding:4px">${['Mixes e rÃ¡dio', 'Playlists', 'Ãlbuns', 'Faixas', 'VÃ­deos', 'Perfis', 'Compras', 'Salvar para depois', 'Baixados'].map((r, i) => `<div class="mi ${i === 3 ? 'h' : ''}" style="height:40px">${r}</div>`).join('')}</div>`;
const volPop = () => `<div class="pop vol" style="right:96px;bottom:104px"><i><b></b></i></div>`;
const outPop = () => `<div class="pop menu" style="right:48px;bottom:100px;width:320px"><div class="eyebrow" style="padding:8px">SaÃ­da de Ã¡udio</div>${[['Alto-falantes (padrÃ£o do sistema)', 0], ['DAC USB Exemplo', 1], ['Fones Bluetooth', 0]].map(r => `<div class="mi ${r[1] ? 'h' : ''}">${ic('device', 16)}${r[0]}${r[1] ? ic('check', 14, 'chev') : ''}</div>`).join('')}<div class="msep"></div><div class="sr" style="padding:8px;min-height:0;border:0"><div class="tx"><b>Bit-perfect (exclusivo)</b><s>Volume fixo em 100%</s></div>${sw(1)}</div></div>`;
const queuePanel = () => `<div class="q"><div class="qh"><b>Fila</b>${ib('bookmark', 16, '', 'Salvar como playlist')}${ib('x', 16, '', 'Fechar')}</div><div class="qb2"><h4>HistÃ³rico</h4>${tracks(2, { off: 8 }).map(r => `<div class="qr">${cv(r.h, 40)}<div class="tx"><b>${r.t}</b><s>${r.a}</s></div></div>`).join('')}
<h4>Tocando agora</h4><div class="qr cur">${cv(NOW.h, 40)}<div class="tx"><b style="color:var(--accent)">${NOW.t}</b><s>${NOW.a}</s></div><span class="eqb"><i></i><i></i><i></i></span></div>
<h4>A seguir de Ãlbum: Noite Azul <span>Limpar</span></h4>${tracks(5, { off: 1 }).map(r => `<div class="qr"><span class="grip">${ic('grip', 14)}</span>${cv(r.h, 40)}<div class="tx"><b>${r.t}</b><s>${r.a}</s></div><span class="mono sub">${r.d}</span></div>`).join('')}</div></div>`;
const queuePage = () => `<div class="col" style="gap:24px"><div style="display:flex;align-items:center;gap:12px"><div class="h1" style="flex:1">Fila</div><span class="btn">${ic('bookmark', 16)}Salvar como playlist</span><span class="btn">${ic('trash', 16)}Limpar</span></div>${tabs(['Fila', 'Recentes'], 0)}${table(tracks(8, { off: 1 }), { play: -1, mid2: 'Ãlbum' }).replace('class="tw "', 'class="tw "')}<div class="sub" style="text-align:center">Faixas adicionadas aparecem aqui.</div></div>`;

const npBase = (inner, hu = 190, solo) => `<div class="np" style="--h:${hu}"><div class="l ${solo ? 'solo' : ''}">${cv(hu, 0, 'ph')}<div class="tt"><h1>${NOW.t}</h1><div class="sub">${NOW.a}</div></div></div>${inner || ''}</div>`;
const npTabs = on => `<div class="rt">${['Faixas semelhantes', 'CrÃ©ditos', 'Letras'].map((t, i) => `<span class="pill ${i === on ? 'on' : ''}">${t}</span>`).join('')}${ib('max', 16, '', 'Expandir')}${ib('chevD', 16, '', 'Fechar')}</div>`;
const lyrics = () => `<div class="r">${npTabs(2)}<div class="lyr"><div>Quando a marÃ© subir de vez</div><div>E o cÃ©u inteiro for azul</div><div class="a">Eu volto pra casa de vidro</div><div>Onde a luz nunca se apaga</div><div>Cada porta Ã© um recomeÃ§o</div><div>E o vento canta o meu nome</div><span class="pill on sync">Sincronizar letra</span></div></div>`;
const credits = () => `<div class="r">${npTabs(1)}<div class="cr">${[['Vocal', 'Luna MarÃ©s'], ['ComposiÃ§Ã£o', 'Luna MarÃ©s, Caio BrandÃ£o'], ['ProduÃ§Ã£o', 'Caio BrandÃ£o'], ['Mixagem', 'EstÃºdio FarÃ³is'], ['MasterizaÃ§Ã£o', 'Rua Sul Mastering']].map(r => `<div><h4>${r[0]}</h4><p>${r[1]}</p></div>`).join('')}<small>LanÃ§amento 2024 Â· â„— 2024 Gravadora Exemplo</small></div></div>`;
const similar = () => `<div class="r">${npTabs(0)}<div style="overflow:hidden">${tracks(7, { off: 5 }).map(r => `<div class="qr" style="height:56px">${cv(r.h, 44)}<div class="tx"><b>${r.t}</b><s>${r.a}</s></div><span class="mono sub">${r.d}</span></div>`).join('')}</div></div>`;
const npEmpty = () => `<div class="np" style="--h:240"><div class="l solo" style="color:var(--t2)">${ib('music', 44)}<div style="text-align:center"><b style="font-size:20px;color:var(--t1)">Nada tocando</b><div>Escolha uma faixa, Ã¡lbum ou playlist</div></div></div></div>`;
const compactWin = lyric => `<div class="stage"><div class="compact ${lyric ? 'lyrics' : ''}">${cv(NOW.h, 0)}<span class="c1">${ic('x', 16)}</span><span class="c2">${ic('mic', 16)}</span>${lyric ? `<div class="ly"><div>E o cÃ©u inteiro for azul</div><div class="a">Eu volto pra casa de vidro</div><div>Onde a luz nunca se apaga</div></div>` : `<div class="bt"><div style="display:flex;align-items:center"><b style="flex:1">${NOW.t}<span class="sub" style="display:block;color:#ffffffb3;font-weight:400">${NOW.a}</span></b>${ic('heart', 16)}</div><div class="bar"><i></i></div><div class="btns">${ib('prev', 18)}${disk('', 'pause')}${ib('next', 18)}</div></div>`}</div></div>`;

const eqGraph = param => `<div class="eqg"><svg width="100%" height="190" viewBox="0 0 760 190" preserveAspectRatio="none" aria-label="Resposta do equalizador"><g stroke="#FFFFFF14">${[1, 2, 3, 4, 5].map(i => `<line x1="0" x2="760" y1="${i * 31.6}" y2="${i * 31.6}"/>`).join('')}${[60, 170, 310, 600, 1000, 3000, 6000, 12000].map((_, i) => `<line y1="0" y2="190" x1="${40 + i * 96}" x2="${40 + i * 96}"/>`).join('')}</g><path d="M0 95 C90 70 140 50 220 62 S360 120 450 100 S600 40 680 70 L760 90" fill="none" stroke="#33FFEE" stroke-width="2.5"/>${[[70, 70], [220, 62], [330, 112], [450, 100], [600, 52], [690, 72]].map(p => `<circle cx="${p[0]}" cy="${p[1]}" r="6" fill="#fff"/>`).join('')}</svg></div>`;
const eqPage = param => `<div class="sg">
<div style="display:flex;align-items:center;gap:12px"><div class="h1" style="flex:1">Equalizador</div>${sw(1)}</div>
${param ? '' : '<div class="warn">Desativado enquanto o bit-perfect estiver ligado.</div>'}
<div style="display:flex;align-items:center;gap:12px">${seg(['GrÃ¡fico', 'ParamÃ©trico'], param ? 1 : 0)}<span class="sub">Faixa ${param ? 'Â±24 dB' : 'Â±12 dB'}</span></div>
${eqGraph(param)}
<div class="sbox"><div class="sr"><div class="tx"><b>PrÃ©-amplificaÃ§Ã£o</b><s>âˆ’12 a +12 dB</s></div>${slider(50)}<span class="mono">0,0 dB</span><span class="pill">AutomÃ¡tico</span></div><div class="sr"><div class="tx"><b>Crossfeed para fones</b></div>${seg(['Desligado', 'Leve', 'MÃ©dio', 'Forte'], 0)}</div></div>
${param ? `<div class="sbox"><div class="ptb" style="color:var(--t2);font-size:10px;letter-spacing:.12em;text-transform:uppercase"><span>Ativa</span><span>Tipo</span><span>FrequÃªncia</span><span>Ganho</span><span>Q</span><span></span></div>${[['Pico', '105 Hz', '+3,0 dB', '1,00'], ['Prateleira baixa', '60 Hz', '+2,0 dB', '0,71'], ['Pico', '2,4 kHz', 'âˆ’1,5 dB', '1,40'], ['Prateleira alta', '10 kHz', '+1,5 dB', '0,71']].map(r => `<div class="ptb">${sw(1)}${cmb(r[0])}<span class="mono">${r[1]}</span><span class="mono">${r[2]}</span><span class="mono">${r[3]}</span>${ib('trash', 14, '', 'Remover')}</div>`).join('')}<div class="ptb" style="border:0"><span class="btn">${ic('plus', 14)}Adicionar banda</span></div></div>`
  : `<div class="bands">${['60', '170', '310', '600', '1k', '3k', '6k', '12k', '14k', '16k'].map((f, i) => `<div><i style="--y:${[35, 40, 52, 60, 55, 48, 40, 32, 28, 26][i]}%"></i>${f}</div>`).join('')}</div>`}
<div><h3>PredefiniÃ§Ãµes</h3>${pills(['Plano', 'ClÃ¡ssica', 'Club', 'Dance', 'Graves', 'Pop', 'Rock', 'Soft', 'Techno', 'Vocal', 'Loudness', 'AudiÃ§Ã£o noturna'], 0)}</div>
<div><h3>Suas predefiniÃ§Ãµes</h3><div style="display:flex;gap:8px"><div class="field big" style="width:180px">Nome</div><span class="btn">Salvar</span><span class="btn">Renomear</span><span class="btn">Apagar</span></div></div>
<div><h3>Perfis Equalizer APO e AutoEQ</h3><div class="ta">Preamp: -6.3 dB<br>Filter 1: ON PK Fc 105 Hz Gain 3.0 dB Q 1.00</div><div style="display:flex;gap:8px;margin-top:8px"><span class="btn">Importar</span><span class="btn">Copiar como Equalizer APO</span><span class="btn">Encontrar seus fones</span></div></div>
<div class="sbox"><div class="sr"><div class="tx"><b>Lembrar para cada saÃ­da</b><s>Trocar de dispositivo restaura o EQ dele.</s></div>${sw(0)}</div></div></div>`;

const sRow = (t, d, c) => `<div class="sr"><div class="tx"><b>${t}</b>${d ? `<s>${d}</s>` : ''}</div>${c}</div>`;
const sBox = (title, rows) => `<div><h3>${title}</h3><div class="sbox">${rows.join('')}</div></div>`;
const setTabs = on => `<div class="sg" style="gap:16px;margin-bottom:24px"><div class="h1">ConfiguraÃ§Ãµes</div><div style="display:flex;gap:16px;align-items:center">${filter('Filtrar configuraÃ§Ãµes').replace('min-width:220px', '')}</div>${tabs(['Geral', 'ReproduÃ§Ã£o', 'Downloads', 'Conta', 'Sobre'], on)}</div>`;
const setGeneral = () => `${setTabs(0)}<div class="sg">${sBox('AparÃªncia', [sRow('Tema', 'Escuro Ã© o Ãºnico tema do kit.', cmb('Escuro')), sRow('Fundo do player', 'Fundo da tela Tocando agora.', seg(['Cor', 'Desfoque'], 1)), sRow('Idioma', '', cmb('Sistema')), sRow('Zoom da interface', '50% a 250%', `<span class="seg"><a>âˆ’</a><a class="on mono">100%</a><a>+</a></span>`), sRow('Capas animadas', '', sw(0)), sRow('Metadados de Ã¡udio', 'Colunas de BPM e tom nas listas.', sw(0)), sRow('Ocultar aba Uploads', '', sw(0)), sRow('Mostrar coleÃ§Ã£o na barra lateral', 'Em vez do flyout.', sw(0))])}
${sBox('Janela e bandeja', [sRow('Manter tocando ao fechar a janela', 'Fechar esconde na bandeja.', sw(0)), sRow('Abrir ao iniciar o sistema', '', sw(0)), sRow('Iniciar minimizado', '', sw(0))])}
${sBox('AvanÃ§ado', [sRow('Modo do proxy', '', seg(['Desligado', 'Sistema', 'HTTP', 'SOCKS5'], 1)), sRow('Aplicar', 'Usando o proxy do sistema.', '<span class="btn">Aplicar</span>')])}</div>`;
const setPlayback = () => `${setTabs(1)}<div class="sg">${sBox('Qualidade de Ã¡udio', [sRow('Qualidade do streaming', 'Max exige plano compatÃ­vel.', `<div style="display:flex;flex-direction:column;gap:8px;align-items:flex-start">${[['Baixa (AAC 96 kbps)', 0], ['Alta (AAC 320 kbps)', 0], ['Lossless (16-bit 44,1 kHz)', 1], ['Max (atÃ© 24-bit 192 kHz)', 0]].map(r => `<span style="display:flex;gap:8px;align-items:center"><span class="rad ${r[1] ? 'on' : ''}"></span>${r[0]}</span>`).join('')}</div>`), sRow('Streaming adaptativo', 'Cai a qualidade em redes lentas.', sw(1)), sRow('Bit-perfect (modo exclusivo)', 'Desliga EQ, normalizaÃ§Ã£o e crossfade.', sw(0))])}
${sBox('Qualidade de vÃ­deo', [sRow('Qualidade do vÃ­deo', '', cmb('AutomÃ¡tica'))])}
${sBox('ReproduÃ§Ã£o neste computador', [sRow('Status', 'Pronto', '<span class="btn">Reconectar</span>'), sRow('Normalizar volume', 'ReplayGain', sw(0)), sRow('Crossfade', 'Desativado com bit-perfect.', `${slider(0, 160)}<span class="mono">Desl.</span>`), sRow('Dispositivo de saÃ­da', '', cmb('PadrÃ£o do sistema')), sRow('Enviar reproduÃ§Ãµes', 'Alimenta histÃ³rico e recomendaÃ§Ãµes.', sw(1)), sRow('ReproduÃ§Ã£o automÃ¡tica', 'Continua com faixas semelhantes.', sw(1)), sRow('ReproduÃ§Ã£o sem pausas', '', sw(1)), sRow('Buffer de saÃ­da', '', seg(['50 ms', '100 ms', '200 ms'], 1)), sRow('Permitir conteÃºdo explÃ­cito', '', sw(1)), sRow('Permitir conteÃºdo de IA', '', sw(0)), sRow('Aplicar e reiniciar reproduÃ§Ã£o', '', '<span class="btn pri">Aplicar</span>')])}
${sBox('Bloqueados', [sRow('Artistas e faixas bloqueados', '', '<span class="btn">Ver</span>')])}
${sBox('Equalizador', [sRow('Equalizador', 'Abrir a pÃ¡gina do equalizador.', `${sw(0)}<span class="btn">Abrir</span>`)])}</div>`;
const setDownloads = () => `${setTabs(2)}<div class="sg">${sBox('Downloads', [sRow('Modo offline', 'SÃ³ downloads, nenhuma requisiÃ§Ã£o Ã  rede.', sw(0)), sRow('Qualidade do download', '', cmb('Igual ao streaming')), sRow('Baixar em conexÃ£o limitada', '', sw(0)), sRow('Downloads simultÃ¢neos', '', cmb('2')), sRow('Remover todos os downloads', '', `<span class="btn danger">${ic('trash', 14)}Remover</span>`)])}
${sBox('Armazenamento', [sRow('Cache de capas', '84 MB', '<span class="btn">Limpar</span>'), sRow('Cache de Ã¡udio', '412 MB de 1 GB', `${sw(1)}${seg(['512 MB', '1 GB', '4 GB'], 1)}`), sRow('HistÃ³rico de reproduÃ§Ã£o', 'Local, nunca enviado.', '<span class="btn">Limpar</span>'), sRow('Baixados', '3,2 GB', ic('chevR', 16))])}</div>`;
const setAccount = () => `${setTabs(3)}<div class="sg"><div class="sbox"><div class="sr" style="padding:20px;gap:20px"><span class="av" style="width:56px;height:56px;font-size:18px">GM</span><div class="tx"><b style="font-size:16px">Gus Munix</b><s>Plano HiFi Plus</s></div><span class="btn">Sair</span></div></div></div>`;
const setAbout = () => `${setTabs(4)}<div class="sg">${sBox('Sobre', [sRow('Talune 0.4.0', 'CrÃ©ditos de bibliotecas de terceiros.', `<span class="btn">${ic('refresh', 14)}Buscar atualizaÃ§Ãµes</span>`), sRow('Novidades', '', '<span class="btn">Abrir</span>'), sRow('Atalhos de teclado', '', '<span class="btn">Abrir</span>'), sRow('CÃ³digo-fonte', '', '<span class="btn">Abrir</span>'), sRow('LicenÃ§as', '', '<span class="btn">Abrir</span>')])}
${sBox('AtualizaÃ§Ãµes', [sRow('Verificar atualizaÃ§Ãµes automaticamente', 'Uma vez por dia, sem dados pessoais.', sw(1)), sRow('Baixar atualizaÃ§Ãµes automaticamente', 'ReinÃ­cio manual.', sw(0)), sRow('Canal', '', seg(['EstÃ¡vel', 'Beta', 'Dev'], 0))])}</div>`;

const loginScreen = () => `<div class="app" style="grid-template-columns:1fr"><div class="login"><div><span class="brand" style="justify-content:center;font-size:28px"><i style="width:28px;height:28px"></i>talune</span><h1>Entre para ouvir</h1><span class="sub" style="font-size:14px">Use sua conta para acessar o catÃ¡logo.</span><span class="btn pri" style="width:100%;justify-content:center">Entrar</span><span class="btn ghost" style="width:100%;justify-content:center">Entrar com navegador</span></div></div></div>`;
const loadingHome = () => `<div class="col"><div class="skel" style="height:32px;width:360px"></div>${grid(6, 3, () => `<div class="skel" style="height:60px"></div>`, 16)}<div>${skeletonGrid(5, 5)}</div><div>${skeletonGrid(5, 5)}</div></div>`;
const errorPage = () => `<div class="col" style="align-items:center;padding-top:120px">${errRow('NÃ£o foi possÃ­vel carregar esta pÃ¡gina')}</div>`;
const offlinePage = () => `<div class="col">${emptyState('wifioff', 'VocÃª estÃ¡ offline', 'SÃ³ os seus downloads estÃ£o disponÃ­veis. Isso precisa de conexÃ£o.', 'Desativar modo offline')}</div>`;
const blocked = () => `<div class="col" style="gap:0">${heroBlock('Playlist', 'Treino pesado', '<b>Gus Munix</b>', '5 FAIXAS', 20)}<div class="acts">${disk()}</div>${table(tracks(5, { off: 6 }), {}).replace(/<div class="tw /g, '<div class="tw " style="opacity:.4" data-x="').replace(/data-x="/g, 'data-x="')}</div>`;
