# Arsitektur Game Multi-Level

Dokumen ini menjelaskan bagaimana esensi Bab 3, 4, dan 5 disatukan dalam satu codebase.

## Prinsip

- **Satu crate WASM, banyak engine.** `game_wasm` mengekspor tiga struct `#[wasm_bindgen]`:
  `GameEngine` (Level 1), `BridgeEngine` (Level 2), `BattleGame` (Level 3). Semua dikompilasi ke
  satu `public/pkg/game_wasm.js`.
- **Tiga modul esensi murni** dipakai bersama: `linalg.rs`, `basis.rs`, `markov.rs`.
- **Satu server Axum**, satu sesi, satu database SQLite per level (tabel terpisah).

## Pemetaan modul ↔ level

```
linalg.rs ──► lib.rs (GameEngine)        Level 1 · Bab 3
basis.rs  ──► level_bridge.rs (BridgeEngine)  Level 2 · Bab 4
markov.rs ──► level_battle.rs (BattleGame)    Level 3 · Bab 5
```

## Alur data

### Level 1 — Bab 3 (vektor)
```
input keyboard/dpad ─► mask ─► GameEngine.set_input/update()
   update: velocity · slide_along_wall · trainer_can_see
   render: framebuffer 240×160 (get_buffer_ptr) ─► putImageData
Simpan ─► POST /api/save {pos_x,pos_y,distance_walked} ─► player_saves
```

### Level 2 — Bab 4 (basis)
```
update: pickup item ─► inventory_mask; basis_is_valid / try_open_bridge
   try_open_bridge: coordinates_in_basis(basis, (4,2)) == (c1,c2)
Simpan ─► POST /api/bridge/save {pos, bridge_open, vector_ids}
        ─► bridge_saves (+ player_vectors upsert)
```

### Level 3 — Bab 5 (Markov)
```
BattleGame: advance_weather ─► advance(WEATHER_TRANSITION) ─► sample
            act()            ─► advance(ENEMY_TRANSITION) ─► sample ─► aksi lawan
courtyard.js: render peta Canvas2D (gerak per petak)
Simpan ─► POST /api/progress {weather, catches, turn?}
        ─► battle_saves + player_catches + battle_logs (unik user,battle,turn → idempoten)
```

## Endpoint & tabel

| Endpoint | Tabel |
| :--- | :--- |
| `POST /api/login` | `users`, `player_saves`, `bridge_saves`, `battle_saves`, `player_vectors`, `player_catches` |
| `POST /api/save` | `player_saves` |
| `POST /api/bridge/save` | `bridge_saves`, `player_vectors` |
| `POST /api/progress` | `battle_saves`, `player_catches`, `battle_logs` |
| `GET /api/battle-logs` | `battle_logs` |

Tabel state dipisah per level agar kolom posisi tidak bentrok:
`player_saves` (Level 1), `bridge_saves` (Level 2), `battle_saves` (Level 3).

## Migrasi

`server/src/main.rs` menjalankan `migrate_schema` yang menerapkan `001_init.sql`,
`002_level2_bridge.sql`, dan `003_level3_battle.sql` sekali per nama, dicatat di tabel
`schema_migrations`. Aman dijalankan berulang setiap server start. `migrate_passwords` tetap
meng-upgrade hash lama (plaintext → Argon2).

## Catatan perilaku yang dipertahankan

- `stationary()` hanya untuk rantai 2×2; cuaca memakai `advance`/`sample` (bukan `stationary`).
- `BattleGame` memakai satu seed LCG untuk cuaca & battle; urutan pemanggilan memengaruhi
  reproduksibilitas hasil sampling.
- `bridge_open` bersifat monoton (`MAX(bridge_open, ?)`): jembatan tidak bisa ditutup lagi.
