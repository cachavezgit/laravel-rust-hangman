# Ahorcado: Laravel Rust

Un juego de ahorcado hecho con [Laravel Rust](https://laravel.com/rust/docs) (`laravel-rust` 0.1.x, beta). No usa Inertia ni Node: es una vista MiniJinja más unas cuantas rutas JSON.

- `src/game.rs`: las reglas del juego, como funciones puras con tests unitarios.
- `src/http/hangman.rs`: los handlers. El estado se guarda en la sesión cifrada (cookie) y la palabra solo se envía al navegador cuando termina la partida.
- `src/routes/web.rs`: las rutas. Usan el grupo `web`, que incluye sesión y CSRF.
- `resources/views/hangman.html`: la interfaz.

## Desarrollo

```sh
cp .env.example .env
cargo run -- key:generate --show   # copia el valor en APP_KEY dentro de .env
cargo run                          # http://127.0.0.1:8000
cargo test
```

## Producción (Docker)

```sh
docker build -t hangman .
docker run -p 8000:8000 -e APP_KEY=base64:... -e APP_URL=https://tu-dominio hangman
```

Se requiere Rust 1.99 o posterior. El healthcheck está en `/up`.
