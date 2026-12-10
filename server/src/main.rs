//! Server V-Resonance: Axum + SQLite.
//!
//! Menyajikan `public/` (halaman game + paket WASM) dan `assets/`, serta
//! menyimpan progres pemain sebagai JSON dari engine WASM.

use argon2::{
    password_hash::{
        Error as PasswordError, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
    },
    Argon2,
};
use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    routing::post,
    Json, Router,
};
use rand_core::{OsRng, RngCore};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;
use tower_http::services::ServeDir;

const SESSION_COOKIE: &str = "v_resonance_session";
const SESSION_TTL: Duration = Duration::from_secs(8 * 60 * 60);
const MAX_STATE_BYTES: usize = 256 * 1024;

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

#[derive(Debug, Serialize)]
struct AuthRes {
    user_id: i64,
    state_json: String,
}

#[derive(Debug, Serialize)]
struct ErrRes {
    error: String,
}

#[derive(Deserialize)]
struct SaveReq {
    state_json: String,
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

/// Cari folder kerja saat server dijalankan dari mana pun.
fn resolve_paths() -> (PathBuf, PathBuf, PathBuf) {
    if Path::new("../public").is_dir() {
        (
            PathBuf::from("game.db"),
            PathBuf::from("../public"),
            PathBuf::from("../assets"),
        )
    } else {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        (
            manifest_dir.join("game.db"),
            manifest_dir.join("../public"),
            manifest_dir.join("../assets"),
        )
    }
}

#[tokio::main]
async fn main() {
    let (db_path, public_dir, assets_dir) = resolve_paths();
    let conn = Connection::open(&db_path).expect("Gagal membuka game.db");
    let init_sql = include_str!("../../migrations/01_init.sql");
    conn.execute_batch(init_sql)
        .expect("Gagal menjalankan migrasi SQLite");

    let state = Arc::new(AppState {
        db: Mutex::new(conn),
        sessions: Mutex::new(HashMap::new()),
        auth_slots: Semaphore::new(2),
    });

    let app = Router::new()
        .route("/api/login", post(login_or_register))
        .route("/api/save", post(save_progress))
        .nest_service("/assets", ServeDir::new(&assets_dir))
        .nest_service("/", ServeDir::new(&public_dir))
        .with_state(state);

    let port: u16 = std::env::var("V_RESONANCE_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(3000);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .unwrap();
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
            )
            .map_err(internal_error)?;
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

    let conn = lock(db)?;
    conn.execute(
        "INSERT OR IGNORE INTO player_saves (user_id) VALUES (?1)",
        [user_id],
    )
    .map_err(internal_error)?;
    let state_json = conn
        .query_row(
            "SELECT state_json FROM player_saves WHERE user_id = ?1",
            [user_id],
            |row| row.get(0),
        )
        .map_err(internal_error)?;
    Ok(AuthRes {
        user_id,
        state_json,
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

fn update_player_save(
    conn: &Connection,
    user_id: i64,
    state_json: &str,
) -> rusqlite::Result<usize> {
    conn.execute(
        "UPDATE player_saves SET state_json = ?1, updated_at = CURRENT_TIMESTAMP WHERE user_id = ?2",
        params![state_json, user_id],
    )
}

async fn save_progress(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<SaveReq>,
) -> Result<&'static str, ApiError> {
    if req.state_json.len() > MAX_STATE_BYTES {
        return Err(api_error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Data simpanan terlalu besar.",
        ));
    }
    serde_json::from_str::<serde_json::Value>(&req.state_json)
        .map_err(|_| api_error(StatusCode::BAD_REQUEST, "state_json bukan JSON yang valid."))?;
    let user_id = {
        let sessions = lock(&state.sessions)?;
        session_token(&headers)
            .and_then(|token| sessions.get(token))
            .filter(|session| session.expires_at > Instant::now())
            .map(|session| session.user_id)
            .ok_or_else(|| {
                api_error(
                    StatusCode::UNAUTHORIZED,
                    "Sesi berakhir. Silakan login kembali.",
                )
            })?
    };
    let conn = lock(&state.db)?;
    let affected = update_player_save(&conn, user_id, &req.state_json).map_err(internal_error)?;
    if affected == 0 {
        return Err(api_error(
            StatusCode::NOT_FOUND,
            "Progres tersimpan untuk akun ini tidak ditemukan.",
        ));
    }
    Ok("OK")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_db() -> Mutex<Connection> {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(include_str!("../../migrations/01_init.sql"))
            .unwrap();
        Mutex::new(conn)
    }

    #[test]
    fn akun_baru_lalu_simpan_dan_muat_kembali() {
        let db = test_db();
        let first = authenticate(
            &db,
            AuthReq {
                username: "uji-sprint26".to_string(),
                password: "Vector-Uji-26!".to_string(),
            },
        )
        .unwrap();
        assert_eq!(first.state_json, "{}");

        let saved = r#"{"hp":7,"day":3,"px":5.0,"pz":-2.0}"#;
        let affected = update_player_save(&db.lock().unwrap(), first.user_id, saved).unwrap();
        assert_eq!(affected, 1);

        let reloaded = authenticate(
            &db,
            AuthReq {
                username: "uji-sprint26".to_string(),
                password: "Vector-Uji-26!".to_string(),
            },
        )
        .unwrap();
        assert_eq!(reloaded.state_json, saved);
    }

    #[test]
    fn kata_sandi_salah_ditolak() {
        let db = test_db();
        authenticate(
            &db,
            AuthReq {
                username: "uji-sandi".to_string(),
                password: "benar".to_string(),
            },
        )
        .unwrap();
        let error = authenticate(
            &db,
            AuthReq {
                username: "uji-sandi".to_string(),
                password: "salah".to_string(),
            },
        )
        .unwrap_err();
        assert_eq!(error.0, StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn kata_sandi_disimpan_sebagai_hash() {
        let db = test_db();
        authenticate(
            &db,
            AuthReq {
                username: "uji-hash".to_string(),
                password: "rahasia".to_string(),
            },
        )
        .unwrap();
        let conn = db.lock().unwrap();
        let stored: String = conn
            .query_row(
                "SELECT password_hash FROM users WHERE username = 'uji-hash'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(stored.starts_with("$argon2"));
        assert!(!stored.contains("rahasia"));
    }
}
