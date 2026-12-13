// Komponen HUD V-Resonance: StatBar, kartu quest, widget waktu/cuaca,
// inventori, dan banner nama area. Semua gaya berasal dari hud.css.

const icon = (name) => `/assets/sprites/${name}.png`;
const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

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
    this.token = 0;
  }

  set(value, max, note = '') {
    this.max = Math.max(1, max);
    const target = Math.max(0, Math.min(value, this.max));
    const token = ++this.token;
    this.note.hidden = !note;
    this.note.textContent = note;
    tween(this.current, target, 320, (v) => {
      if (token !== this.token) return; // animasi lama tidak boleh menimpa yang baru
      this.current = v;
      this.fill.style.width = `${(v / this.max) * 100}%`;
      this.value.textContent = `${Math.round(v)}/${this.max}`;
    });
  }
}

class QuestCard {
  constructor(root) {
    this.root = root;
    this.title = root.querySelector('.quest-card__title');
    this.fill = root.querySelector('.quest-card__fill');
    this.count = root.querySelector('.quest-card__count');
    this.toggle = root.querySelector('.quest-card__toggle');
    this.toggle.addEventListener('click', () => {
      const collapsed = this.root.classList.toggle('is-collapsed');
      this.toggle.setAttribute('aria-expanded', String(!collapsed));
      this.toggle.textContent = collapsed ? '▸' : '▾';
    });
  }

  set(summary) {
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
  }
}

function setClock(label) {
  const [day = 'Hari 1', phase = 'Pagi', weather = 'Cerah'] = label.split(' · ');
  document.getElementById('clock-day').textContent = day;
  document.getElementById('clock-phase').textContent = phase;
  document.getElementById('weather-name').textContent = weather;
  const weatherIcon = document.getElementById('weather-icon');
  const name = weather.toLowerCase();
  weatherIcon.src = icon(name.includes('badai') ? 'ui_storm' : name.includes('hujan') ? 'ui_rain' : 'ui_sun');
  weatherIcon.alt = weather;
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
  let area = null;
  let bannerTimer = 0;

  function setArea(name) {
    if (!name || name === area) return;
    area = name;
    const detail = name.match(/^(.*?)\s*\((.*)\)$/);
    bannerName.textContent = detail ? detail[1].replace(/^Abyss · /, '') : name;
    bannerSub.textContent = detail ? `Abyss · ${detail[2]}` : name === 'Desa' ? 'Lembah Resonansi' : '';
    banner.classList.remove('is-visible');
    void banner.offsetWidth; // paksa reflow agar animasi bisa diputar ulang
    banner.classList.add('is-visible');
    clearTimeout(bannerTimer);
    bannerTimer = setTimeout(() => banner.classList.remove('is-visible'), 2800);
  }

  return {
    update({ stamina: staminaValue, staminaNote = '', hp: hpValue, maxHp, clock, quest: questSummary, coins, wheat, crystal, potion, seeds, area: nextArea }) {
      stamina.set(staminaValue, 100, staminaNote);
      hp.set(hpValue, maxHp);
      setClock(clock);
      quest.set(questSummary);
      fields.coins.textContent = coins;
      fields.wheat.textContent = wheat;
      fields.crystal.textContent = crystal;
      fields.potion.textContent = potion;
      fields.seeds.textContent = seeds;
      setArea(nextArea);
    },

    reset() {
      stamina.set(100, 100);
      hp.set(10, 10);
      quest.set('-');
      area = null;
      clearTimeout(bannerTimer);
      banner.classList.remove('is-visible');
      for (const field of Object.values(fields)) field.textContent = '0';
    },
  };
}
