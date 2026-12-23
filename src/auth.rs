use axum::{extract::{Request, State}, middleware::Next};

use crate::state::AppState;



fn auth_with_key(State(state): State<AppState>, req: Request, next: Next) {

    let Some(tenant) = req.headers().get("x-tenant-id").and_then(|x| x.to_str().ok())  else {
        todo!();
    }; /* .filter(|x| {
        println!("{}", String::from(**x));
        String::from(x)
    }); */


}