use laravel::prelude::*;

use crate::http::hangman;

pub fn routes(route: &mut Router) {
    route.get("/", hangman::index);
    route.get("/game", hangman::show);
    route.post("/game/new", hangman::new);
    route.post("/game/guess", hangman::guess);
}
