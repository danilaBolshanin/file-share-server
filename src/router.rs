use axum::Router;
use tower_http::trace::TraceLayer;

use crate::{
    AppState,
    handlers::{
        auth::auth_handler, file::file_handler, file_list::file_list_handler, users::users_handler,
    },
};

pub fn create_router(app_state: AppState) -> Router {
    let api_route = Router::new()
        .nest("/auth", auth_handler())
        .nest("/users", users_handler())
        .nest("/file", file_handler())
        .nest("/list", file_list_handler())
        .layer(TraceLayer::new_for_http());

    Router::new().nest("/api", api_route).with_state(app_state)
}
