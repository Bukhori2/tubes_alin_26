// V-Resonance - prototipe inti: kebun (santai) + dungeon (combat) di dunia 3D
// dengan sprite pixel 2D sebagai billboard.
import * as THREE from 'three';
import { loadPixelTexture, makeBillboard } from './sprites.js';

const SPRITES = './assets/sprites/';
const DAY_LENGTH = 120; // detik nyata untuk satu hari in-game
const WORLD_LIMIT = 38;
const SAVE_KEY = 'v-resonance-save-v1';

const app = document.getElementById('app');
const ui = {
  clock: document.getElementById('clock'),
  hpFill: document.getElementById('hp-fill'),
  hpText: document.getElementById('hp-text'),
  wheat: document.getElementById('inv-wheat'),
  crystal: document.getElementById('inv-crystal'),
  potion: document.getElementById('inv-potion'),
  seeds: document.getElementById('inv-seeds'),
  prompt: document.getElementById('prompt'),
  toast: document.getElementById('toast'),
};

const state = {
  hp: 10,
  maxHp: 10,
  seeds: 6,
  wheat: 0,
  crystal: 0,
  potion: 1,
  day: 1,
  timeOfDay: 0.3,
  waveActive: false,
};

// ---------------------------------------------------------------- render dasar
const renderer = new THREE.WebGLRenderer({ antialias: false });
renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
renderer.setSize(window.innerWidth, window.innerHeight);
renderer.outputColorSpace = THREE.SRGBColorSpace;
app.prepend(renderer.domElement);

const scene = new THREE.Scene();
scene.background = new THREE.Color(0x8ec9e8);
scene.fog = new THREE.Fog(0x8ec9e8, 34, 78);

const camera = new THREE.PerspectiveCamera(55, window.innerWidth / window.innerHeight, 0.1, 220);

const hemi = new THREE.HemisphereLight(0xffffff, 0x445522, 1.0);
const sun = new THREE.DirectionalLight(0xfff2cc, 1.4);
sun.position.set(18, 32, 12);
scene.add(hemi, sun);

addEventListener('resize', () => {
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(window.innerWidth, window.innerHeight);
});

// ---------------------------------------------------------------- tekstur
const loader = new THREE.TextureLoader();
const tex = {};
const TEX_NAMES = [
  'player_idle', 'player_walk1', 'player_walk2',
  'slime_idle', 'slime_hop',
  'tree', 'house', 'portal', 'crystal', 'potion',
  'wheat_0', 'wheat_1', 'wheat_2', 'wheat_3',
];

async function loadTextures() {
  await Promise.all(TEX_NAMES.map(async (name) => {
    tex[name] = await loadPixelTexture(loader, `${SPRITES}${name}.png`);
  }));
}

// ---------------------------------------------------------------- dunia
const PORTAL = new THREE.Vector3(-14, 0, 6);
const HOUSE = new THREE.Vector3(10, 0, -8);
const world = new THREE.Group();
scene.add(world);
const plots = [];

function buildWorld() {
  // tanah
  const ground = new THREE.Mesh(
    new THREE.PlaneGeometry(90, 90),
    new THREE.MeshStandardMaterial({ color: 0x5a8f4a, roughness: 1 }),
  );
  ground.rotation.x = -Math.PI / 2;
  world.add(ground);

  // zona kedalaman (lebih gelap)
  const dungeonFloor = new THREE.Mesh(
    new THREE.CircleGeometry(11, 36),
    new THREE.MeshStandardMaterial({ color: 0x3a3248, roughness: 1 }),
  );
  dungeonFloor.rotation.x = -Math.PI / 2;
  dungeonFloor.position.set(PORTAL.x, 0.02, PORTAL.z);
  world.add(dungeonFloor);

  // jalan setapak
  const path = new THREE.Mesh(
    new THREE.PlaneGeometry(3.6, 26),
    new THREE.MeshStandardMaterial({ color: 0x8a6a48, roughness: 1 }),
  );
  path.rotation.x = -Math.PI / 2;
  path.position.set(3, 0.01, 0);
  world.add(path);

  // pohon
  const treeSpots = [
    [-20, -14], [-24, 8], [-8, -18], [16, 10], [22, -4],
    [18, 18], [-4, 20], [26, 6], [-18, -24], [8, -16],
  ];
  for (const [x, z] of treeSpots) {
    const tree = makeBillboard(tex.tree, { width: 5, height: 5 });
    tree.position.set(x, 0, z);
    world.add(tree);
  }

  // rumah & portal
  const house = makeBillboard(tex.house, { width: 6.5, height: 6.5 });
  house.position.set(HOUSE.x, 0, HOUSE.z);
  world.add(house);

  const portal = makeBillboard(tex.portal, { width: 5, height: 5 });
  portal.position.set(PORTAL.x, 0, PORTAL.z);
  world.add(portal);

  // petak kebun 3x2
  const soilMat = new THREE.MeshStandardMaterial({ color: 0x6b4a2f, roughness: 1 });
  for (let i = 0; i < 6; i++) {
    const x = 5 + (i % 3) * 2.6;
    const z = 4 + Math.floor(i / 3) * 2.6;
    const soil = new THREE.Mesh(new THREE.BoxGeometry(2.2, 0.3, 2.2), soilMat);
    soil.position.set(x, 0.15, z);
    world.add(soil);
    const crop = makeBillboard(tex.wheat_0, { width: 1.9, height: 1.9 });
    crop.position.set(x, 0.95, z);
    crop.visible = false;
    world.add(crop);
    plots.push({ x, z, crop, planted: false, stage: 0, timer: 0 });
  }
}

// ---------------------------------------------------------------- pemain
const player = {
  sprite: makeBillboard(tex.player_idle, { width: 2.2, height: 2.2 }),
  pos: new THREE.Vector3(0, 0, 0),
  speed: 7,
  animTimer: 0,
  attackCd: 0,
  invuln: 0,
};
scene.add(player.sprite);

let camYaw = 0;
let camDist = 16;

// kontrol kamera 3D: drag untuk memutar, scroll untuk zoom
{
  let dragging = false;
  let lastX = 0;
  const canvas = renderer.domElement;
  canvas.addEventListener('pointerdown', (e) => { dragging = true; lastX = e.clientX; });
  addEventListener('pointerup', () => { dragging = false; });
  addEventListener('pointermove', (e) => {
    if (!dragging) return;
    camYaw -= (e.clientX - lastX) * 0.006;
    lastX = e.clientX;
  });
  canvas.addEventListener('wheel', (e) => {
    e.preventDefault();
    camDist = THREE.MathUtils.clamp(camDist + e.deltaY * 0.02, 8, 26);
  }, { passive: false });
}

// ---------------------------------------------------------------- input
const keys = new Set();
addEventListener('keydown', (e) => {
  if (['KeyW', 'KeyA', 'KeyS', 'KeyD', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Space'].includes(e.code)) {
    e.preventDefault();
  }
  keys.add(e.code);
  if (e.code === 'KeyE') interact();
  if (e.code === 'Space' || e.code === 'KeyJ') attack();
  if (e.code === 'KeyQ') usePotion();
});
addEventListener('keyup', (e) => keys.delete(e.code));
addEventListener('blur', () => keys.clear());

// ---------------------------------------------------------------- kebun
function nearestPlot() {
  let best = null;
  let bestDist = 2.0;
  for (const plot of plots) {
    const d = Math.hypot(plot.x - player.pos.x, plot.z - player.pos.z);
    if (d < bestDist) { best = plot; bestDist = d; }
  }
  return best;
}

function setCropTexture(plot) {
  const texture = [tex.wheat_0, tex.wheat_1, tex.wheat_2, tex.wheat_3][plot.stage];
  if (plot.crop.material.map !== texture) {
    plot.crop.material.map = texture;
    plot.crop.material.needsUpdate = true;
  }
}

function plant(plot) {
  if (state.seeds <= 0) { toast('Benih habis.'); return; }
  state.seeds -= 1;
  plot.planted = true;
  plot.stage = 0;
  plot.timer = 0;
  plot.crop.visible = true;
  setCropTexture(plot);
  toast('Benih gandum ditanam.');
}

function harvest(plot) {
  state.wheat += 2;
  state.seeds += 1;
  plot.planted = false;
  plot.stage = 0;
  plot.timer = 0;
  plot.crop.visible = false;
  toast('Panen: gandum +2, benih +1.');
}

function interact() {
  const plot = nearestPlot();
  if (plot) {
    if (!plot.planted) plant(plot);
    else if (plot.stage === 3) harvest(plot);
    else toast('Tanaman belum siap dipanen.');
    return;
  }
  if (player.pos.distanceTo(PORTAL) < 3) startWave();
}

// ---------------------------------------------------------------- combat
const enemies = [];
const drops = [];

function spawnSlime(x, z, fromWave = false) {
  const sprite = makeBillboard(tex.slime_idle, { width: 1.8, height: 1.8 });
  sprite.position.set(x, 0.9, z);
  scene.add(sprite);
  enemies.push({
    sprite,
    pos: new THREE.Vector3(x, 0, z),
    hp: 3,
    atkCd: 0,
    hitFlash: 0,
    wander: new THREE.Vector3(1, 0, 0),
    wanderTimer: 0,
    fromWave,
  });
}

function dropCrystal(x, z) {
  const sprite = makeBillboard(tex.crystal, { width: 1.1, height: 1.1 });
  sprite.position.set(x, 0.6, z);
  scene.add(sprite);
  drops.push({ sprite, pos: new THREE.Vector3(x, 0, z) });
}

function killEnemy(enemy) {
  const index = enemies.indexOf(enemy);
  if (index >= 0) enemies.splice(index, 1);
  scene.remove(enemy.sprite);
  enemy.sprite.material.dispose();
  dropCrystal(enemy.pos.x, enemy.pos.z);
  if (enemy.fromWave) {
    const remaining = enemies.filter((e) => e.fromWave).length;
    if (remaining === 0 && state.waveActive) {
      state.waveActive = false;
      state.crystal += 3;
      toast('Gelombang selesai! +3 kristal.');
    }
  }
}

function startWave() {
  if (state.waveActive) { toast('Gelombang masih berlangsung.'); return; }
  state.waveActive = true;
  for (let i = 0; i < 3; i++) {
    const angle = Math.random() * Math.PI * 2;
    spawnSlime(PORTAL.x + Math.cos(angle) * 4, PORTAL.z + Math.sin(angle) * 4, true);
  }
  toast('Gelombang kedalaman dimulai!');
}

const attackRing = new THREE.Mesh(
  new THREE.RingGeometry(1.2, 3.0, 28),
  new THREE.MeshBasicMaterial({ color: 0xfff2cc, transparent: true, opacity: 0, side: THREE.DoubleSide }),
);
attackRing.rotation.x = -Math.PI / 2;
attackRing.position.y = 0.12;
scene.add(attackRing);
let attackFlash = 0;

function attack() {
  if (player.attackCd > 0) return;
  player.attackCd = 0.45;
  attackFlash = 1;
  for (const enemy of [...enemies]) {
    if (enemy.pos.distanceTo(player.pos) > 3.2) continue;
    enemy.hp -= 2;
    enemy.hitFlash = 0.15;
    const knock = enemy.pos.clone().sub(player.pos).setY(0).normalize();
    enemy.pos.addScaledVector(knock, 1.2);
    if (enemy.hp <= 0) killEnemy(enemy);
  }
}

function damagePlayer(amount) {
  if (player.invuln > 0) return;
  player.invuln = 1;
  state.hp -= amount;
  if (state.hp <= 0) {
    state.hp = state.maxHp;
    player.pos.set(0, 0, 0);
    toast('Kamu tumbang... kembali ke pondok.');
  }
}

function usePotion() {
  if (state.potion <= 0) { toast('Tidak ada ramuan.'); return; }
  if (state.hp >= state.maxHp) { toast('Nyawa sudah penuh.'); return; }
  state.potion -= 1;
  state.hp = Math.min(state.maxHp, state.hp + 5);
  toast('Ramuan diminum: +5 nyawa.');
}

// ---------------------------------------------------------------- waktu
const SKY_KEYS = [
  [0.0, 0x0b1026], [0.22, 0xf2a65a], [0.3, 0x8ec9e8], [0.6, 0x8ec9e8],
  [0.72, 0xe88a4a], [0.8, 0x0b1026], [1.0, 0x0b1026],
];
const colorA = new THREE.Color();
const colorB = new THREE.Color();

function skyColor(t) {
  for (let i = 0; i < SKY_KEYS.length - 1; i++) {
    const [t0, c0] = SKY_KEYS[i];
    const [t1, c1] = SKY_KEYS[i + 1];
    if (t >= t0 && t <= t1) {
      const k = (t - t0) / (t1 - t0 || 1);
      colorA.setHex(c0);
      colorB.setHex(c1);
      return colorA.clone().lerp(colorB, k);
    }
  }
  return new THREE.Color(0x0b1026);
}

function sunLevel(t) {
  return Math.max(0.15, 1 - Math.abs(t - 0.45) * 2.4);
}

function timeLabel(t) {
  if (t < 0.22 || t >= 0.8) return 'Malam';
  if (t < 0.4) return 'Pagi';
  if (t < 0.55) return 'Siang';
  return 'Sore';
}

// ---------------------------------------------------------------- HUD
let toastTimer = 0;
function toast(message) {
  ui.toast.textContent = message;
  ui.toast.style.opacity = '1';
  toastTimer = 2.2;
}

function updateHud() {
  ui.clock.innerHTML = `Hari <b>${state.day}</b> · ${timeLabel(state.timeOfDay)}`;
  ui.hpFill.style.width = `${Math.max(0, state.hp) / state.maxHp * 100}%`;
  ui.hpText.textContent = `${Math.max(0, state.hp)}/${state.maxHp}`;
  ui.wheat.textContent = state.wheat;
  ui.crystal.textContent = state.crystal;
  ui.potion.textContent = state.potion;
  ui.seeds.textContent = state.seeds;
}

function updatePrompt() {
  const plot = nearestPlot();
  if (plot) {
    ui.prompt.style.display = 'block';
    ui.prompt.textContent = !plot.planted
      ? 'E · Tanam benih gandum'
      : plot.stage === 3
        ? 'E · Panen gandum'
        : 'Gandum sedang tumbuh...';
  } else if (player.pos.distanceTo(PORTAL) < 3) {
    ui.prompt.style.display = 'block';
    ui.prompt.textContent = state.waveActive ? 'Gelombang kedalaman berlangsung...' : 'E · Mulai gelombang kedalaman';
  } else {
    ui.prompt.style.display = 'none';
  }
}

// ---------------------------------------------------------------- simpan/muat
function saveGame() {
  try {
    localStorage.setItem(SAVE_KEY, JSON.stringify({
      hp: state.hp,
      seeds: state.seeds,
      wheat: state.wheat,
      crystal: state.crystal,
      potion: state.potion,
      day: state.day,
      timeOfDay: state.timeOfDay,
      px: player.pos.x,
      pz: player.pos.z,
      plots: plots.map((p) => ({ planted: p.planted, stage: p.stage, timer: p.timer })),
    }));
  } catch (error) {
    console.warn('Gagal menyimpan:', error);
  }
}

function loadGame() {
  let data = null;
  try {
    data = JSON.parse(localStorage.getItem(SAVE_KEY));
  } catch {
    data = null;
  }
  if (!data) return;
  state.hp = data.hp ?? state.hp;
  state.seeds = data.seeds ?? state.seeds;
  state.wheat = data.wheat ?? state.wheat;
  state.crystal = data.crystal ?? state.crystal;
  state.potion = data.potion ?? state.potion;
  state.day = data.day ?? state.day;
  state.timeOfDay = data.timeOfDay ?? state.timeOfDay;
  player.pos.set(data.px || 0, 0, data.pz || 0);
  if (Array.isArray(data.plots)) {
    plots.forEach((plot, i) => {
      const saved = data.plots[i];
      if (!saved) return;
      plot.planted = saved.planted;
      plot.stage = saved.stage;
      plot.timer = saved.timer;
      plot.crop.visible = plot.planted;
      setCropTexture(plot);
    });
  }
  toast('Progres dimuat dari simpanan.');
}

// ---------------------------------------------------------------- loop
let lastTime = performance.now();
let spawnTimer = 4;

function loop(now) {
  const dt = Math.min((now - lastTime) / 1000, 0.05);
  lastTime = now;

  // waktu dunia
  state.timeOfDay += dt / DAY_LENGTH;
  if (state.timeOfDay >= 1) {
    state.timeOfDay -= 1;
    state.day += 1;
  }
  const level = sunLevel(state.timeOfDay);
  const sky = skyColor(state.timeOfDay);
  scene.background.copy(sky);
  scene.fog.color.copy(sky);
  hemi.intensity = 0.3 + level * 0.8;
  sun.intensity = 0.2 + level * 1.2;

  // pemain
  player.attackCd = Math.max(0, player.attackCd - dt);
  player.invuln = Math.max(0, player.invuln - dt);
  let mx = 0;
  let mz = 0;
  if (keys.has('KeyW') || keys.has('ArrowUp')) mz -= 1;
  if (keys.has('KeyS') || keys.has('ArrowDown')) mz += 1;
  if (keys.has('KeyA') || keys.has('ArrowLeft')) mx -= 1;
  if (keys.has('KeyD') || keys.has('ArrowRight')) mx += 1;
  const moving = mx !== 0 || mz !== 0;
  if (moving) {
    const len = Math.hypot(mx, mz);
    player.pos.x = THREE.MathUtils.clamp(player.pos.x + (mx / len) * player.speed * dt, -WORLD_LIMIT, WORLD_LIMIT);
    player.pos.z = THREE.MathUtils.clamp(player.pos.z + (mz / len) * player.speed * dt, -WORLD_LIMIT, WORLD_LIMIT);
    player.animTimer += dt;
    const texture = Math.floor(player.animTimer * 7) % 2 ? tex.player_walk1 : tex.player_walk2;
    if (player.sprite.material.map !== texture) {
      player.sprite.material.map = texture;
      player.sprite.material.needsUpdate = true;
    }
  } else if (player.sprite.material.map !== tex.player_idle) {
    player.sprite.material.map = tex.player_idle;
    player.sprite.material.needsUpdate = true;
  }
  const bob = moving ? Math.abs(Math.sin(player.animTimer * 9)) * 0.1 : Math.sin(now * 0.003) * 0.04;
  player.sprite.position.set(player.pos.x, 1.1 + bob, player.pos.z);

  // kamera mengikuti
  const target = new THREE.Vector3(
    player.pos.x + Math.sin(camYaw) * camDist,
    camDist * 0.75,
    player.pos.z + Math.cos(camYaw) * camDist,
  );
  camera.position.lerp(target, 1 - Math.pow(0.0015, dt));
  camera.lookAt(player.pos.x, 1, player.pos.z);

  // kebun tumbuh
  for (const plot of plots) {
    if (!plot.planted || plot.stage >= 3) continue;
    plot.timer += dt;
    if (plot.timer >= 8) {
      plot.timer = 0;
      plot.stage += 1;
      setCropTexture(plot);
    }
  }

  // musuh
  for (const enemy of [...enemies]) {
    const toPlayer = player.pos.clone().sub(enemy.pos).setY(0);
    const dist = toPlayer.length();
    let vx = 0;
    let vz = 0;
    if (dist < 10) {
      const dir = toPlayer.clone().normalize();
      vx = dir.x * 2.4;
      vz = dir.z * 2.4;
    } else {
      enemy.wanderTimer -= dt;
      if (enemy.wanderTimer <= 0) {
        enemy.wanderTimer = 1.5 + Math.random() * 2;
        const angle = Math.random() * Math.PI * 2;
        enemy.wander.set(Math.cos(angle), 0, Math.sin(angle));
      }
      vx = enemy.wander.x * 0.8;
      vz = enemy.wander.z * 0.8;
    }
    enemy.pos.x = THREE.MathUtils.clamp(enemy.pos.x + vx * dt, -WORLD_LIMIT, WORLD_LIMIT);
    enemy.pos.z = THREE.MathUtils.clamp(enemy.pos.z + vz * dt, -WORLD_LIMIT, WORLD_LIMIT);
    enemy.sprite.position.set(enemy.pos.x, 0.9 + Math.sin(now * 0.005 + enemy.pos.x) * 0.08, enemy.pos.z);
    enemy.atkCd = Math.max(0, enemy.atkCd - dt);
    if (enemy.hitFlash > 0) {
      enemy.hitFlash -= dt;
      enemy.sprite.material.color.setHex(0xff6666);
    } else {
      enemy.sprite.material.color.setHex(0xffffff);
    }
    if (dist < 1.5 && enemy.atkCd <= 0) {
      enemy.atkCd = 1.2;
      damagePlayer(1);
    }
  }

  // spawn malam
  spawnTimer -= dt;
  if (level < 0.35 && spawnTimer <= 0 && enemies.length < 6) {
    spawnTimer = 5;
    spawnSlime(PORTAL.x + (Math.random() - 0.5) * 14, PORTAL.z + (Math.random() - 0.5) * 14);
  } else if (level >= 0.35) {
    spawnTimer = Math.max(spawnTimer, 2);
  }

  // kristal jatuhan
  for (const drop of [...drops]) {
    drop.sprite.position.y = 0.6 + Math.sin(now * 0.006) * 0.12;
    if (drop.pos.distanceTo(player.pos) < 1.6) {
      state.crystal += 1;
      scene.remove(drop.sprite);
      drop.sprite.material.dispose();
      drops.splice(drops.indexOf(drop), 1);
      toast('Kristal +1');
    }
  }

  // kilatan serangan
  attackFlash = Math.max(0, attackFlash - dt * 5);
  attackRing.material.opacity = attackFlash * 0.6;
  attackRing.position.set(player.pos.x, 0.12, player.pos.z);

  // toast
  if (toastTimer > 0) {
    toastTimer -= dt;
    if (toastTimer <= 0) ui.toast.style.opacity = '0';
  }

  updateHud();
  updatePrompt();
  renderer.render(scene, camera);
}

// ---------------------------------------------------------------- mulai
async function init() {
  await loadTextures();
  buildWorld();
  loadGame();
  setInterval(saveGame, 5000);
  addEventListener('beforeunload', saveGame);
  lastTime = performance.now();
  renderer.setAnimationLoop(loop);
}

init().catch((error) => {
  console.error(error);
  ui.toast.textContent = 'Gagal memuat game. Jalankan lewat server lokal.';
  ui.toast.style.opacity = '1';
});
