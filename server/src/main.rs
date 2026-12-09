use argon2::{
    password_hash::{
        Error as PasswordError, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
    },
    Argon2,
};
use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    routing::{get, post},
    Json, Router,
};
use rand_core::{OsRng, RngCore};
use rusqlite::{params, Connection, OptionalExtension, Row, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;
use tower_http::services::ServeDir;

#[path = "../../game_wasm/src/tower.rs"]
mod tower;
#[path = "../../game_wasm/src/vector_items.rs"]
mod vector_items;
use tower::{MAP_COLUMNS, MAP_ID, MAP_ROWS};
use vector_items::VECTOR_ITEMS;

const SESSION_COOKIE: &str = "vector_valley_session";
const SESSION_TTL: Duration = Duration::from_secs(8 * 60 * 60);

type ApiError = (StatusCode, Json<ErrRes>);

struct AppState {
    db: Mutex<Connection>,
    sessions: Mutex<HashMap<String, Session>>,
    auth_slots: Semaphore,
}

struct Session {
    user_id: i64,
    expires_at: Instant,
}

#[derive(Deserialize)]
struct AuthReq {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct AuthRes {
    user_id: i64,
    level1: Level1State,
    level2: Level2State,
    level3: Level3State,
}

#[derive(Serialize)]
struct Level1State {
    pos_x: f32,
    pos_y: f32,
    distance_walked: f32,
}

#[derive(Serialize)]
struct Level2State {
    pos_x: f32,
    pos_y: f32,
    map_id: String,
    bridge_open: bool,
    vector_ids: Vec<u8>,
}

#[derive(Serialize)]
struct Level3State {
    weather: i64,
    catches: Vec<i64>,
}

#[derive(Serialize)]
struct ErrRes {
    error: String,
}

#[derive(Deserialize)]
struct SaveReq {
    pos_x: f32,
    pos_y: f32,
    #[serde(default)]
    distance_walked: f32,
}

#[derive(Deserialize)]
struct BridgeSaveReq {
    pos_x: f32,
    pos_y: f32,
    map_id: Option<String>,
    #[serde(default)]
    bridge_open: bool,
    #[serde(default)]
    vector_ids: Vec<u8>,
}

#[derive(Serialize)]
struct StateResponse {
    state: Progress,
}

#[derive(Serialize)]
struct Progress {
    weather: i64,
    catches: Vec<i64>,
}

#[derive(Deserialize)]
struct ProgressRequest {
    weather: i64,
    catches: Vec<i64>,
    turn: Option<Turn>,
}

#[derive(Deserialize, Serialize, PartialEq, Eq)]
struct Turn {
    battle_id: String,
    turn_no: i64,
    encounter: i64,
    action: String,
    enemy_action: String,
    player_hp: i64,
    enemy_hp: i64,
    outcome: String,
}

impl ProgressRequest {
    fn validate(&self) -> Result<(), ApiError> {
        if !(0..=2).contains(&self.weather) {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "Cuaca harus bernilai 0 sampai 2.",
            ));
        }
        let mut seen = [false; 3];
        for &id in &self.catches {
            if !(1..=3).contains(&id) || seen[(id - 1) as usize] {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "ID tangkapan harus unik dan bernilai 1 sampai 3.",
                ));
            }
            seen[(id - 1) as usize] = true;
        }
        if let Some(turn) = &self.turn {
            if turn.turn_no <= 0
                || !(0..=3).contains(&turn.encounter)
                || turn.player_hp < 0
                || turn.enemy_hp < 0
                || [
                    &turn.battle_id,
                    &turn.action,
                    &turn.enemy_action,
                    &turn.outcome,
                ]
                .iter()
                .any(|value| value.trim().is_empty())
            {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "Log giliran tidak valid.",
                ));
            }
        }
        Ok(())
    }
}

fn api_error(status: StatusCode, message: &str) -> ApiError {
    (
        status,
        Json(ErrRes {
            error: message.to_string(),
        }),
    )
}

fn internal_error(error: impl std::fmt::Display) -> ApiError {
    eprintln!("{error}");
    api_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Terjadi kesalahan server.",
    )
}

fn lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>, ApiError> {
    mutex.lock().map_err(internal_error)
}

fn hash_password(password: &str) -> Result<String, PasswordError> {
    let salt = SaltString::generate(&mut OsRng);
    Ok(Argon2::default()
        .hash_password(password.as_bytes(), &salt)?
        .to_string())
}

fn migrate_passwords(conn: &mut Connection) -> Result<(), Box<dyn std::error::Error>> {
    conn.pragma_update(None, "secure_delete", true)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let legacy = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('users') WHERE name = 'password')",
        [],
        |row| row.get::<_, bool>(0),
    )?;
    if legacy {
        tx.execute_batch("ALTER TABLE users RENAME COLUMN password TO password_hash;")?;
        let accounts = {
            let mut stmt = tx.prepare("SELECT id, password_hash FROM users")?;
            let rows = stmt.query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        for (id, password) in accounts {
            let hash = hash_password(&password).map_err(|error| error.to_string())?;
            tx.execute(
                "UPDATE users SET password_hash = ?1 WHERE id = ?2",
                params![hash, id],
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}

fn resolve_paths() -> (PathBuf, PathBuf) {
    if Path::new("../public").is_dir() {
        (PathBuf::from("game.db"), PathBuf::from("../public"))
    } else {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        (manifest_dir.join("game.db"), manifest_dir.join("../public"))
    }
}

fn migrate_schema(conn: &mut Connection) -> rusqlite::Result<()> {
    conn.pragma_update(None, "foreign_keys", true)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            name TEXT PRIMARY KEY,
            applied_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
        );",
    )?;
    for (name, sql) in [
        ("001_init", include_str!("../../migrations/001_init.sql")),
        (
            "002_level2_bridge",
            include_str!("../../migrations/002_level2_bridge.sql"),
        ),
        (
            "003_level3_battle",
            include_str!("../../migrations/003_level3_battle.sql"),
        ),
    ] {
        let applied = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE name = ?1)",
            [name],
            |row| row.get::<_, bool>(0),
        )?;
        if !applied {
            tx.execute_batch(sql)?;
            tx.execute("INSERT INTO schema_migrations (name) VALUES (?1)", [name])?;
        }
    }
    tx.commit()
}

#[tokio::main]
async fn main() {
    let (db_path, public_dir) = resolve_paths();
    let mut conn = Connection::open(&db_path).expect("Gagal membuka game.db");
    migrate_schema(&mut conn).expect("Gagal menjalankan migrasi SQLite");
    migrate_passwords(&mut conn).expect("Gagal menjalankan migrasi kata sandi");

    let state = Arc::new(AppState {
        db: Mutex::new(conn),
        sessions: Mutex::new(HashMap::new()),
        auth_slots: Semaphore::new(2),
    });
    let app = Router::new()
        .route("/api/login", post(login_or_register))
        .route("/api/save", post(save_level1))
        .route("/api/bridge/save", post(save_level2))
        .route("/api/progress", post(save_level3))
        .route("/api/battle-logs", get(battle_logs))
        .nest_service("/", ServeDir::new(&public_dir))
        .with_state(state);

    let port = std::env::var("VECTOR_VALLEY_PORT").map_or(3000, |value| {
        value
            .parse::<u16>()
            .expect("VECTOR_VALLEY_PORT harus berupa nomor port")
    });
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .unwrap();
    let port = listener.local_addr().unwrap().port();
    println!("Database SQLite: {}", db_path.display());
    println!("Folder statis: {}", public_dir.display());
    println!("Server berjalan di http://localhost:{port}");
    axum::serve(listener, app).await.unwrap();
}

fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find_map(|(name, value)| (name == SESSION_COOKIE).then_some(value))
}

fn session_user(state: &AppState, headers: &HeaderMap) -> Result<i64, ApiError> {
    let sessions = lock(&state.sessions)?;
    session_token(headers)
        .and_then(|token| sessions.get(token))
        .filter(|session| session.expires_at > Instant::now())
        .map(|session| session.user_id)
        .ok_or_else(|| {
            api_error(
                StatusCode::UNAUTHORIZED,
                "Sesi berakhir. Silakan login kembali.",
            )
        })
}

fn find_user(conn: &Connection, username: &str) -> rusqlite::Result<Option<(i64, String)>> {
    conn.query_row(
        "SELECT id, password_hash FROM users WHERE username = ?1",
        [username],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
}

fn authenticate(db: &Mutex<Connection>, req: AuthReq) -> Result<AuthRes, ApiError> {
    let username = req.username.trim();
    let existing = {
        let conn = lock(db)?;
        find_user(&conn, username).map_err(internal_error)?
    };
    let (user_id, stored_hash) = match existing {
        Some(user) => user,
        None => {
            let hash = hash_password(&req.password).map_err(internal_error)?;
            let conn = lock(db)?;
            conn.execute(
                "INSERT INTO users (username, password_hash) VALUES (?1, ?2) ON CONFLICT(username) DO NOTHING",
                params![username, hash],
            ).map_err(internal_error)?;
            find_user(&conn, username)
                .map_err(internal_error)?
                .ok_or_else(|| internal_error("Akun tidak ditemukan setelah registrasi"))?
        }
    };
    let parsed_hash = PasswordHash::new(&stored_hash).map_err(internal_error)?;
    match Argon2::default().verify_password(req.password.as_bytes(), &parsed_hash) {
        Ok(()) => (),
        Err(PasswordError::Password) => {
            return Err(api_error(
                StatusCode::UNAUTHORIZED,
                "Kata sandi untuk akun ini salah.",
            ))
        }
        Err(error) => return Err(internal_error(error)),
    }

    let mut conn = lock(db)?;
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(internal_error)?;
    tx.execute(
        "INSERT OR IGNORE INTO player_saves (user_id) VALUES (?1)",
        [user_id],
    )
    .map_err(internal_error)?;
    tx.execute(
        "INSERT OR IGNORE INTO bridge_saves (user_id) VALUES (?1)",
        [user_id],
    )
    .map_err(internal_error)?;
    tx.execute(
        "INSERT OR IGNORE INTO battle_saves (user_id) VALUES (?1)",
        [user_id],
    )
    .map_err(internal_error)?;

    let (pos_x, pos_y, distance_walked) = tx
        .query_row(
            "SELECT pos_x, pos_y, distance_walked FROM player_saves WHERE user_id = ?1",
            [user_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .map_err(internal_error)?;
    let (bpos_x, bpos_y, map_id, bridge_open) = tx
        .query_row(
            "SELECT pos_x, pos_y, map_id, bridge_open FROM bridge_saves WHERE user_id = ?1",
            [user_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .map_err(internal_error)?;
    let vector_ids = {
        let mut stmt = tx
            .prepare("SELECT item_id FROM player_vectors WHERE user_id = ?1 ORDER BY item_id")
            .map_err(internal_error)?;
        let rows = stmt
            .query_map([user_id], |row| row.get(0))
            .map_err(internal_error)?
            .collect::<rusqlite::Result<Vec<u8>>>()
            .map_err(internal_error)?;
        rows
    };
    let response = read_progress(&tx, user_id).map_err(internal_error)?;
    tx.commit().map_err(internal_error)?;

    Ok(AuthRes {
        user_id,
        level1: Level1State {
            pos_x,
            pos_y,
            distance_walked,
        },
        level2: Level2State {
            pos_x: bpos_x,
            pos_y: bpos_y,
            map_id,
            bridge_open,
            vector_ids,
        },
        level3: Level3State {
            weather: response.state.weather,
            catches: response.state.catches,
        },
    })
}

async fn login_or_register(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<AuthReq>,
) -> Result<(HeaderMap, Json<AuthRes>), ApiError> {
    if req.username.trim().is_empty() || req.password.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Nama pengguna dan kata sandi wajib diisi.",
        ));
    }
    let auth_state = Arc::clone(&state);
    let response = tokio::task::spawn_blocking(move || {
        let _permit = auth_state.auth_slots.try_acquire().map_err(|_| {
            api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "Server sedang sibuk. Coba login lagi.",
            )
        })?;
        authenticate(&auth_state.db, req)
    })
    .await
    .map_err(internal_error)??;

    let mut random = [0; 32];
    OsRng.try_fill_bytes(&mut random).map_err(internal_error)?;
    let token = SaltString::encode_b64(&random)
        .map_err(internal_error)?
        .to_string();
    let mut response_headers = HeaderMap::new();
    let cookie = format!(
        "{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={}",
        SESSION_TTL.as_secs(),
    );
    response_headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(internal_error)?,
    );
    response_headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));

    let mut sessions = lock(&state.sessions)?;
    let now = Instant::now();
    sessions.retain(|_, session| session.expires_at > now);
    if let Some(previous) = session_token(&headers) {
        sessions.remove(previous);
    }
    sessions.insert(
        token,
        Session {
            user_id: response.user_id,
            expires_at: now + SESSION_TTL,
        },
    );
    Ok((response_headers, Json(response)))
}

async fn save_level1(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<SaveReq>,
) -> Result<&'static str, ApiError> {
    let user_id = session_user(&state, &headers)?;
    let conn = lock(&state.db)?;
    let affected = conn
        .execute(
            "UPDATE player_saves
             SET pos_x = ?1, pos_y = ?2, distance_walked = ?3, updated_at = CURRENT_TIMESTAMP
             WHERE user_id = ?4",
            params![req.pos_x, req.pos_y, req.distance_walked, user_id],
        )
        .map_err(internal_error)?;
    if affected == 0 {
        return Err(api_error(
            StatusCode::NOT_FOUND,
            "Progres tersimpan untuk akun ini tidak ditemukan.",
        ));
    }
    Ok("OK")
}

async fn save_level2(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<BridgeSaveReq>,
) -> Result<&'static str, ApiError> {
    let user_id = session_user(&state, &headers)?;
    let mut conn = lock(&state.db)?;
    let tx = conn.transaction().map_err(internal_error)?;
    let valid_position = (0.0..(MAP_COLUMNS * 16) as f32).contains(&req.pos_x)
        && (0.0..(MAP_ROWS * 16) as f32).contains(&req.pos_y);
    if !valid_position || req.map_id.as_deref().is_some_and(|id| id != MAP_ID) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Lantai atau posisi tidak valid.",
        ));
    }
    let affected = tx
        .execute(
            "UPDATE bridge_saves
             SET pos_x = ?1, pos_y = ?2, bridge_open = MAX(bridge_open, ?3),
                 updated_at = CURRENT_TIMESTAMP
             WHERE user_id = ?4",
            params![req.pos_x, req.pos_y, req.bridge_open, user_id],
        )
        .map_err(internal_error)?;
    if affected == 0 {
        return Err(api_error(
            StatusCode::NOT_FOUND,
            "Progres tersimpan untuk akun ini tidak ditemukan.",
        ));
    }
    for id in req.vector_ids {
        let Some(&(label, x, y)) = VECTOR_ITEMS.get(usize::from(id)) else {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "ID item vektor tidak dikenal.",
            ));
        };
        tx.execute(
            "INSERT INTO player_vectors (user_id, item_id, label, x, y)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (user_id, item_id) DO NOTHING",
            params![user_id, id, label, x, y],
        )
        .map_err(internal_error)?;
    }
    tx.commit().map_err(internal_error)?;
    Ok("OK")
}

fn read_progress(conn: &Connection, user_id: i64) -> rusqlite::Result<StateResponse> {
    let weather = conn.query_row(
        "SELECT current_weather FROM battle_saves WHERE user_id = ?1",
        [user_id],
        |row| row.get(0),
    )?;
    let mut stmt =
        conn.prepare("SELECT catch_id FROM player_catches WHERE user_id = ?1 ORDER BY catch_id")?;
    let catches = stmt
        .query_map([user_id], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(StateResponse {
        state: Progress { weather, catches },
    })
}

fn read_turn(row: &Row<'_>) -> rusqlite::Result<Turn> {
    Ok(Turn {
        battle_id: row.get(0)?,
        turn_no: row.get(1)?,
        encounter: row.get(2)?,
        action: row.get(3)?,
        enemy_action: row.get(4)?,
        player_hp: row.get(5)?,
        enemy_hp: row.get(6)?,
        outcome: row.get(7)?,
    })
}

async fn save_level3(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<ProgressRequest>,
) -> Result<Json<StateResponse>, ApiError> {
    let user_id = session_user(&state, &headers)?;
    req.validate()?;
    tokio::task::spawn_blocking(move || persist_progress(&state.db, user_id, req))
        .await
        .map_err(internal_error)?
        .map(Json)
}

fn persist_progress(
    db: &Mutex<Connection>,
    user_id: i64,
    req: ProgressRequest,
) -> Result<StateResponse, ApiError> {
    let mut conn = lock(db)?;
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(internal_error)?;
    if let Some(turn) = req.turn {
        let inserted = tx.execute(
            "INSERT INTO battle_logs
                (user_id, battle_id, turn_no, encounter, action, enemy_action, player_hp, enemy_hp, outcome)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT (user_id, battle_id, turn_no) DO NOTHING",
            params![user_id, turn.battle_id, turn.turn_no, turn.encounter, turn.action,
                turn.enemy_action, turn.player_hp, turn.enemy_hp, turn.outcome],
        ).map_err(internal_error)?;
        if inserted == 0 {
            let saved_turn = tx.query_row(
                "SELECT battle_id, turn_no, encounter, action, enemy_action, player_hp, enemy_hp, outcome
                 FROM battle_logs WHERE user_id = ?1 AND battle_id = ?2 AND turn_no = ?3",
                params![user_id, turn.battle_id, turn.turn_no],
                read_turn,
            ).map_err(internal_error)?;
            if saved_turn != turn {
                return Err(api_error(
                    StatusCode::CONFLICT,
                    "Log untuk giliran ini sudah tersimpan.",
                ));
            }
            let response = read_progress(&tx, user_id).map_err(internal_error)?;
            tx.commit().map_err(internal_error)?;
            return Ok(response);
        }
    }
    tx.execute(
        "UPDATE battle_saves SET current_weather = ?1, updated_at = CURRENT_TIMESTAMP WHERE user_id = ?2",
        params![req.weather, user_id],
    ).map_err(internal_error)?;
    for id in req.catches {
        tx.execute(
            "INSERT INTO player_catches (user_id, catch_id) VALUES (?1, ?2)
             ON CONFLICT (user_id, catch_id) DO NOTHING",
            params![user_id, id],
        )
        .map_err(internal_error)?;
    }
    let response = read_progress(&tx, user_id).map_err(internal_error)?;
    tx.commit().map_err(internal_error)?;
    Ok(response)
}

async fn battle_logs(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<([(header::HeaderName, &'static str); 1], Json<Vec<Turn>>), ApiError> {
    let user_id = session_user(&state, &headers)?;
    let logs = tokio::task::spawn_blocking(move || {
        let conn = lock(&state.db)?;
        let mut stmt = conn.prepare(
            "SELECT battle_id, turn_no, encounter, action, enemy_action, player_hp, enemy_hp, outcome
             FROM battle_logs WHERE user_id = ?1 ORDER BY id",
        ).map_err(internal_error)?;
        let rows = stmt.query_map([user_id], read_turn).map_err(internal_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(internal_error)
    })
    .await
    .map_err(internal_error)??;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(logs)))
}
