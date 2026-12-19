// Komponen HUD V-Resonance: StatBar, kartu quest, widget waktu/cuaca,
// inventori, banner area, notifikasi, dan efek game feel.
// Semua gaya berasal dari hud.css.

const icon = (name) => `/assets/sprites/${name}.png`;
const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

const TOAST_ICONS = {
  world: 'ui_scroll',
  quest: 'ui_scroll',
  save: 'ui_save',
  item: 'ui_coin',
};

const RESOURCE_NAMES = {
  wheat: 'Gandum',
  crystal: 'Kristal',
  potion: 'Ramuan',
  seeds: 'Benih',
};

// Tween angka kecil memakai requestAnimationFrame (padanan Tween Godot).
function tween(from, to, duration, onStep) {
  if (reducedMotion.matches || duration <= 0 || from === to) {
    onStep(to);
    return;
  }
  const start = performance.now();
  function frame(now) {
    const t = Math.min(1, (now - start) / duration);
    const eased = 1 - Math.pow(1 - t, 3);
    onStep(from + (to - from) * eased);
    if (t < 1) requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
}

// Mainkan ulang animasi pop pada sebuah elemen.
function pop(el) {
  if (!el || reducedMotion.matches) return;
  el.classList.remove('is-pop');
  void el.offsetWidth; // paksa reflow agar animasi bisa diputar ulang
  el.classList.add('is-pop');
}

// Perbarui angka HUD; hanya memicu pop bila nilainya benar-benar berubah.
function setNumber(el, value) {
  const text = String(value ?? 0);
  if (!el || el.textContent === text) return;
  el.textContent = text;
  pop(el);
}

// Teks melayang di atas elemen jangkar, mis. "+5 Koin".
function floatText(anchor, text) {
  if (!anchor || reducedMotion.matches) return;
  const rect = anchor.getBoundingClientRect();
  const node = document.createElement('span');
  node.className = 'float-text';
  node.textContent = text;
  node.style.left = `${rect.left + rect.width / 2}px`;
  node.style.top = `${rect.bottom + 2}px`;
  // Di luar #hud agar koordinat viewport tidak ikut terkena zoom skala UI.
  document.body.append(node);
  node.addEventListener('animationend', () => node.remove());
}

// Ikon + bar + label angka, dipakai untuk Stamina dan Nyawa.
class StatBar {
  constructor(root, { iconName, label, tone }) {
    this.root = root;
    root.classList.add('stat', `stat--${tone}`);
    root.innerHTML = `
      <img class="stat__icon" src="${icon(iconName)}" alt="" width="18" height="18" />
      <div class="stat__body">
        <div class="stat__head">
          <span class="stat__label">${label}</span>
          <span class="stat__value">-</span>
        </div>
        <div class="stat__track"><div class="stat__fill"></div></div>
        <span class="stat__note" hidden></span>
      </div>`;
    this.fill = root.querySelector('.stat__fill');
    this.value = root.querySelector('.stat__value');
    this.note = root.querySelector('.stat__note');
    this.current = 0;
    this.max = 1;
    this.target = null;
    this.token = 0;
    this.hurtTimer = 0;
  }

  set(value, max, note = '') {
    this.max = Math.max(1, max);
    const target = Math.max(0, Math.min(value, this.max));
    const token = ++this.token;
    if (this.target !== null && target < this.target) this.hurt();
    if (this.target !== null && target !== this.target) pop(this.value);
    this.target = target;
    this.note.hidden = !note;
    this.note.textContent = note;
    tween(this.current, target, 320, (v) => {
      if (token !== this.token) return; // animasi lama tidak boleh menimpa yang baru
      this.current = v;
      this.fill.style.width = `${(v / this.max) * 100}%`;
      this.value.textContent = `${Math.round(v)}/${this.max}`;
    });
  }

  // Kedip merah + getar ringan saat nyawa berkurang.
  hurt() {
    if (reducedMotion.matches) return;
    const root = this.root;
    root.classList.remove('is-hurt');
    void root.offsetWidth;
    root.classList.add('is-hurt');
    clearTimeout(this.hurtTimer);
    this.hurtTimer = setTimeout(() => root.classList.remove('is-hurt'), 1000);
  }
}

class QuestCard {
  constructor(root) {
    this.root = root;
    this.title = root.querySelector('.quest-card__title');
    this.fill = root.querySelector('.quest-card__fill');
    this.count = root.querySelector('.quest-card__count');
    this.toggle = root.querySelector('.quest-card__toggle');
    this.last = null;
    this.toggle.addEventListener('click', () => {
      const collapsed = this.root.classList.toggle('is-collapsed');
      this.toggle.setAttribute('aria-expanded', String(!collapsed));
      this.toggle.textContent = collapsed ? '▸' : '▾';
    });
  }

  // Mengembalikan true bila ringkasan quest berubah.
  set(summary) {
    const changed = summary !== this.last;
    this.last = summary;
    let title = summary;
    let progress = 0;
    let count = 0;
    const ratio = summary.match(/^(.*) · (\d+)\/(\d+)$/);
    if (ratio) {
      title = ratio[1];
      progress = Number(ratio[2]);
      count = Math.max(1, Number(ratio[3]));
    } else if (summary && summary !== '-') {
      // "Semua quest selesai!" dan pesan lain tanpa rasio.
      progress = 1;
      count = 1;
    }
    this.title.textContent = title || '-';
    this.title.title = title || '';
    this.count.textContent = count ? `${progress}/${count}` : '–';
    this.fill.style.width = count ? `${Math.min(100, (progress / count) * 100)}%` : '0%';
    if (changed) pop(this.count);
    return changed;
  }
}

function setClock(label, tint) {
  const [day = 'Hari 1', phase = 'Pagi', weather = 'Cerah', time = ''] = label.split(' · ');
  document.getElementById('clock-day').textContent = day;
  document.getElementById('clock-phase').textContent = time + ' ' + phase;
  document.getElementById('weather-name').textContent = weather;
  const weatherIcon = document.getElementById('weather-icon');
  const name = weather.toLowerCase();
  weatherIcon.src = icon(name.includes('petir') ? 'ui_storm' : name.includes('salju') ? 'ui_snow' : name.includes('angin') ? 'ui_wind' : name.includes('hujan') ? 'ui_rain' : 'ui_sun');
  weatherIcon.alt = weather;
  if (tint) tint.dataset.phase = phase;
}

export function createHud() {
  const stamina = new StatBar(document.getElementById('stat-stamina'), {
    iconName: 'ui_bolt',
    label: 'Stamina',
    tone: 'stamina',
  });
  const hp = new StatBar(document.getElementById('stat-hp'), {
    iconName: 'ui_heart',
    label: 'Nyawa',
    tone: 'hp',
  });
  const quest = new QuestCard(document.getElementById('quest-card'));
  const fields = {
    coins: document.getElementById('hud-coins'),
    wheat: document.getElementById('inv-wheat'),
    crystal: document.getElementById('inv-crystal'),
    potion: document.getElementById('inv-potion'),
    seeds: document.getElementById('inv-seeds'),
  };
  const banner = document.getElementById('area-banner');
  const bannerName = document.getElementById('area-banner-name');
  const bannerSub = document.getElementById('area-banner-sub');
  const tint = document.getElementById('time-tint');
  const fade = document.getElementById('fade');
  const toastStack = document.getElementById('toast');
  let area = null;
  let bannerTimer = 0;
  let fadeTimer = 0;
  let lastToast = '';
  let lastQuest = null;
  let resources = null;

  // Fade singkat saat berpindah area atau berganti hari.
  function transition() {
    if (reducedMotion.matches || !fade) return;
    fade.classList.remove('is-active');
    void fade.offsetWidth;
    fade.classList.add('is-active');
    clearTimeout(fadeTimer);
    fadeTimer = setTimeout(() => fade.classList.remove('is-active'), 750);
  }

  // Tumpukan notifikasi; tiap pesan hilang sendiri setelah beberapa detik.
  function notify(text, kind = 'world') {
    if (!text || !toastStack) return;
    const node = document.createElement('div');
    node.className = `toast toast--${kind}`;
    const img = document.createElement('img');
    img.src = icon(TOAST_ICONS[kind] ?? TOAST_ICONS.world);
    img.alt = '';
    const label = document.createElement('span');
    label.textContent = text;
    node.append(img, label);
    toastStack.append(node);
    while (toastStack.children.length > 4) toastStack.firstElementChild.remove();
    setTimeout(() => {
      node.classList.add('is-leaving');
      setTimeout(() => node.remove(), 260);
    }, 2400);
  }

  // Pesan toast dari engine hanya ditampilkan sekali per teks baru.
  function updateToast(text) {
    if (text && text !== lastToast) notify(text, 'world');
    lastToast = text;
  }

  function setArea(name) {
    if (!name || name === area) return;
    const first = area === null;
    area = name;
    const detail = name.match(/^(.*?)\s*\((.*)\)$/);
    bannerName.textContent = detail ? detail[1].replace(/^Abyss · /, '') : name;
    bannerSub.textContent = detail ? `Abyss · ${detail[2]}` : name === 'Desa' ? 'Lembah Resonansi' : '';
    banner.classList.remove('is-visible');
    void banner.offsetWidth; // paksa reflow agar animasi bisa diputar ulang
    banner.classList.add('is-visible');
    clearTimeout(bannerTimer);
    bannerTimer = setTimeout(() => banner.classList.remove('is-visible'), 2800);
    if (!first) transition();
  }

  return {
    update({ stamina: staminaValue, staminaNote = '', hp: hpValue, maxHp, clock, quest: questSummary, coins, wheat, crystal, potion, seeds, area: nextArea }) {
      stamina.set(staminaValue, 100, staminaNote);
      hp.set(hpValue, maxHp);
      setClock(clock, tint);
      setArea(nextArea);

      const changed = quest.set(questSummary);
      if (changed && lastQuest !== null) notify('Quest diperbarui', 'quest');
      lastQuest = questSummary;

      const values = { coins, wheat, crystal, potion, seeds };
      const gained = [];
      for (const [key, el] of Object.entries(fields)) {
        const value = values[key];
        if (resources) {
          const delta = value - resources[key];
          if (delta > 0) {
            if (key === 'coins') floatText(el, `+${delta} Koin`);
            else gained.push(`${RESOURCE_NAMES[key]} +${delta}`);
          }
        }
        setNumber(el, value);
      }
      if (resources && gained.length) notify(`Item baru: ${gained.join(' · ')}`, 'item');
      resources = values;
    },

    updateToast,
    notify,
    transition,

    reset() {
      stamina.set(100, 100);
      hp.set(10, 10);
      quest.set('-');
      area = null;
      lastToast = '';
      lastQuest = null;
      resources = null;
      if (toastStack) toastStack.replaceChildren();
      clearTimeout(bannerTimer);
      clearTimeout(fadeTimer);
      banner.classList.remove('is-visible');
      if (fade) fade.classList.remove('is-active');
      for (const field of Object.values(fields)) field.textContent = '0';
    },
  };
}
