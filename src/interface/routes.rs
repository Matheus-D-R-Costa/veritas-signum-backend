use crate::interface::api::{auth_controller, proof_controller};
use crate::interface::middlewares::auth_middleware::auth_middleware;
use crate::interface::state::AppState;
use axum::{
    Router, middleware,
    routing::{get, post},
};

pub fn create_router(state: AppState) -> Router {
    let auth_routes = Router::new()
        .route("/register", post(auth_controller::register))
        .route("/login", post(auth_controller::login));

    let proof_routes = Router::new()
        .route(
            "/",
            post(proof_controller::upload_proof).get(proof_controller::list_proofs),
        )
        .route("/:id", get(proof_controller::get_proof))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    let public_proof_routes =
        Router::new().route("/verify/:hash", get(proof_controller::verify_proof));

    Router::new()
        .nest("/api/auth", auth_routes)
        .nest("/api/proofs", proof_routes)
        .nest("/api", public_proof_routes)
        .with_state(state)
}
