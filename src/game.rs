//! Hangman rules: pure functions over a serializable game state.

use serde::{Deserialize, Serialize};

const MAX_WRONG: usize = 6;

const WORDS: &[&str] = &[
    "LARAVEL", "RUST", "COMPILADOR", "SERVIDOR", "PROTOTIPO", "FERROCARRIL", "MURCIELAGO",
    "TECLADO", "PANTALLA", "ALGORITMO", "VARIABLE", "FUNCION", "MEMORIA", "PROGRAMA",
    "BIBLIOTECA", "MONTAÑA", "ARAÑA", "GUITARRA", "CHOCOLATE", "ELEFANTE", "MARIPOSA",
    "VOLCAN", "TORMENTA", "ASTRONAUTA", "PINGUINO", "CANGREJO", "DINOSAURIO", "HELICOPTERO",
    "TERMINAL", "CONTENEDOR", "SINTAXIS", "TIBURON", "CALABAZA", "PIRAMIDE", "ESPAÑOL",
];

#[derive(Serialize, Deserialize, Clone)]
pub struct State {
    pub word: String,
    pub guessed: Vec<char>,
    pub wrong: Vec<char>,
    pub max_wrong: usize,
    pub masked: String,
    pub status: Status,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Playing,
    Won,
    Lost,
}

fn is_letter(c: char) -> bool {
    c.is_ascii_uppercase() || c == 'Ñ'
}

fn refresh(mut s: State) -> State {
    s.masked = s
        .word
        .chars()
        .map(|c| if s.guessed.contains(&c) { c.to_string() } else { "_".into() })
        .collect::<Vec<_>>()
        .join(" ");
    s.status = if s.word.chars().all(|c| s.guessed.contains(&c)) {
        Status::Won
    } else if s.wrong.len() >= s.max_wrong {
        Status::Lost
    } else {
        Status::Playing
    };
    s
}

pub fn new_game() -> State {
    let word = WORDS[fastrand::usize(..WORDS.len())].to_string();
    refresh(State {
        word,
        guessed: vec![],
        wrong: vec![],
        max_wrong: MAX_WRONG,
        masked: String::new(),
        status: Status::Playing,
    })
}

pub fn guess(state: State, letter: &str) -> Result<State, String> {
    let mut chars = letter.trim().chars().flat_map(char::to_uppercase);
    let c = match (chars.next(), chars.next()) {
        (Some(c), None) if is_letter(c) => c,
        _ => return Err("Envía una sola letra (A-Z o Ñ)".into()),
    };
    let mut s = refresh(state);
    if s.status != Status::Playing {
        return Err("La partida ya terminó".into());
    }
    if s.guessed.contains(&c) || s.wrong.contains(&c) {
        return Ok(s); // repeated letter: no penalty
    }
    if s.word.contains(c) {
        s.guessed.push(c);
    } else {
        s.wrong.push(c);
    }
    Ok(refresh(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(word: &str) -> State {
        refresh(State { word: word.into(), guessed: vec![], wrong: vec![], max_wrong: MAX_WRONG, masked: String::new(), status: Status::Playing })
    }

    #[test]
    fn win() {
        let mut s = game("RUST");
        for l in ["r", "u", "s", "t"] { s = guess(s, l).unwrap(); }
        assert_eq!(s.status, Status::Won);
        assert_eq!(s.masked, "R U S T");
    }

    #[test]
    fn lose_and_repeat_no_penalty() {
        let mut s = game("RUST");
        s = guess(s, "a").unwrap();
        s = guess(s, "a").unwrap();
        assert_eq!(s.wrong.len(), 1);
        for l in ["b", "c", "d", "e", "f"] { s = guess(s, l).unwrap(); }
        assert_eq!(s.status, Status::Lost);
        assert!(guess(s, "r").is_err());
    }

    #[test]
    fn enye_and_invalid() {
        let s = guess(game("ARAÑA"), "ñ").unwrap();
        assert_eq!(s.masked, "_ _ _ Ñ _");
        assert!(guess(game("RUST"), "ab").is_err());
        assert!(guess(game("RUST"), "1").is_err());
    }
}

