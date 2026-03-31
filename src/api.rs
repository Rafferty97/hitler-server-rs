use crate::game::TestState;
use crate::session::SessionManager;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::net::TcpListener;

#[derive(Deserialize)]
struct SetTestStateRequest {
    test_state: TestState,
}

#[derive(Serialize)]
struct SetTestStateResponse {
    success: bool,
    message: String,
}

pub async fn make_router(manager: &'static SessionManager) -> Router {
    Router::new()
        .route("/sessions", get(get_sessions))
        .route("/pastgames", get(get_past_games))
        .route("/game/:id", get(get_game_state))
        .route("/game/:id/test-state", post(set_test_state))
        .with_state(manager)
}

pub async fn listen(port: u16) -> TcpListener {
    let listener = TcpListener::bind(format!("127.0.0.1:{}", port))
        .await
        .expect("could not bind to port");
    log::info!("Listening on {}", listener.local_addr().unwrap());
    listener
}

async fn get_sessions(State(manager): State<&SessionManager>) -> Result<Json<impl Serialize>, StatusCode> {
    Ok(Json(json!({
        "num_sessions": manager.num_games()
    })))
}

async fn get_past_games(State(manager): State<&SessionManager>) -> Result<Json<impl Serialize>, StatusCode> {
    let games: Vec<_> = manager
        .past_games()
        .iter()
        .map(|(id, stats)| {
            let mut json = serde_json::to_value(stats).unwrap_or(json!({}));
            json.as_object_mut().unwrap().insert("id".into(), (*id).into());
            json
        })
        .collect();

    Ok(Json(json!({
        "games": games
    })))
}

async fn get_game_state(
    Path(game_id): Path<String>,
    State(manager): State<&SessionManager>,
) -> Result<Json<impl Serialize>, StatusCode> {
    match manager.find_game(&game_id) {
        Ok(session_handle) => {
            let session = session_handle.lock().unwrap();
            let state = session.state().map_err(|err| {
                eprintln!("{err:?}");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
            Ok(Json(state))
        }
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}

async fn set_test_state(
    Path(game_id): Path<String>,
    State(manager): State<&SessionManager>,
    Json(request): Json<SetTestStateRequest>,
) -> Result<Json<SetTestStateResponse>, StatusCode> {
    match manager.find_game(&game_id) {
        Ok(session_handle) => {
            let mut session = session_handle.lock().unwrap();

            match session.mutate_game(|game| {
                game.set_test_state(request.test_state);
                Ok(())
            }) {
                Ok(()) => Ok(Json(SetTestStateResponse {
                    success: true,
                    message: format!("Game state set to {:?}", request.test_state),
                })),
                Err(err) => {
                    eprintln!("Error setting test state: {:?}", err);
                    Err(StatusCode::BAD_REQUEST)
                }
            }
        }
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}
