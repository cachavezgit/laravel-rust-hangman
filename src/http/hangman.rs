//! Hangman handlers. The game lives in the encrypted session; the secret word
//! is only sent to the browser once the game is over.

use laravel::prelude::*;
use laravel::view::View;
use serde_json::{Value, json};

use crate::game::{self, State, Status};

const KEY: &str = "hangman";

#[laravel::input]
#[validate(anyone)]
pub struct Guess {
    #[validate(required, max_length(4))]
    letter: String,
}

pub async fn index() -> View {
    view("hangman", ())
}

pub async fn show(session: Session) -> Json<Value> {
    let state = session.get::<State>(KEY).unwrap_or_else(|| start(&session));
    Json(present(&state))
}

pub async fn new(session: Session) -> Json<Value> {
    Json(present(&start(&session)))
}

pub async fn guess(session: Session, Valid(input): Valid<Guess>) -> Response {
    let state = session.get::<State>(KEY).unwrap_or_else(|| start(&session));
    match game::guess(state, &input.letter) {
        Ok(state) => {
            session.put(KEY, &state);
            Json(present(&state)).into_response()
        }
        Err(error) => (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "error": error }))).into_response(),
    }
}

fn start(session: &Session) -> State {
    let state = game::new_game();
    session.put(KEY, &state);
    state
}

fn present(state: &State) -> Value {
    let mut out = serde_json::to_value(state).expect("state serializes");
    if state.status == Status::Playing {
        out.as_object_mut().unwrap().remove("word");
    }
    out
}
