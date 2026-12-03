# Ahorcado: Laravel Rust

Un juego de ahorcado hecho con [Laravel Rust](https://laravel.com/rust/docs), el framework de Laravel escrito en Rust (`laravel-rust` 0.1.x, beta).

**En vivo:** https://hangman.ivansystems.xyz

## Características

- 6 intentos, palabras en español, soporte para la **Ñ**.
- Teclado en pantalla y teclado físico.
- La palabra secreta **nunca llega al navegador** mientras se juega: el estado vive en la sesión cifrada del servidor.
- Validación tipada (`Valid<T>`), protección CSRF y sesión en cookie cifrada, igual que en Laravel.
- Sin Inertia, sin Node y sin base de datos: un solo binario más una vista MiniJinja.

## Estructura

```
src/
├── main.rs              # Application::configure(): rutas y healthcheck /up
├── game.rs              # Reglas del juego, como funciones puras con tests
├── http/hangman.rs      # Handlers: sesión, validación y respuestas JSON
└── routes/web.rs        # Rutas (grupo web: sesión y CSRF)
resources/views/
└── hangman.html         # Interfaz (MiniJinja)
```

### Rutas

| Método | Ruta          | Descripción                              |
| ------ | ------------- | ---------------------------------------- |
| GET    | `/`           | Página del juego                         |
| GET    | `/game`       | Estado actual (crea una partida si no hay) |
| POST   | `/game/new`   | Nueva partida                            |
| POST   | `/game/guess` | Adivinar una letra: `{"letter": "a"}`    |
| GET    | `/up`         | Healthcheck                              |

Las rutas `POST` requieren el token CSRF en el header `X-CSRF-TOKEN`. La vista lo incluye en `<meta name="csrf-token">`.

## Requisitos

- Rust **1.99** o posterior (`rustup update`)

## Desarrollo

```sh
cp .env.example .env
cargo run -- key:generate --show   # copia el valor en APP_KEY dentro de .env
cargo run                          # http://127.0.0.1:8000
cargo test
```

## Producción

En producción, la app solo responde a peticiones dirigidas al host que indica `APP_URL`.

Variables mínimas:

```env
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:...                 # genera uno distinto al de desarrollo
APP_URL=https://tu-dominio
SESSION_DRIVER=cookie
SESSION_SECURE_COOKIE=true
SERVER_HOST=127.0.0.1
SERVER_PORT=5010
```

### Con Docker

```sh
docker build -t hangman .
docker run -p 8000:8000 -e APP_KEY=base64:... -e APP_URL=https://tu-dominio hangman
```

### En una Raspberry Pi con Cloudflare Tunnel (despliegue actual)

1. Compila el binario para arm64. Si tu máquina también es arm64, por ejemplo un Mac con Apple Silicon, puedes sacarlo de la imagen Docker:
   ```sh
   docker build -t hangman .
   id=$(docker create hangman) && docker cp $id:/app/hangman ./hangman && docker rm $id
   ```
2. Copia `hangman`, `resources/`, `public/` y el `.env` de producción a `/opt/hangman`, y crea `/opt/hangman/storage`.
3. Crea el servicio en `/etc/systemd/system/hangman.service`:
   ```ini
   [Unit]
   Description=Hangman (Laravel Rust)
   After=network.target

   [Service]
   User=<usuario>
   WorkingDirectory=/opt/hangman
   ExecStart=/opt/hangman/hangman
   Restart=on-failure

   [Install]
   WantedBy=multi-user.target
   ```
   Actívalo con `sudo systemctl enable --now hangman`.
4. Agrega la regla en `/etc/cloudflared/config.yml`, antes del `http_status:404` final:
   ```yaml
   - hostname: hangman.tu-dominio
     service: http://localhost:5010
   ```
5. Crea el registro DNS y reinicia el túnel:
   ```sh
   cloudflared tunnel route dns <tunnel-id> hangman.tu-dominio
   sudo systemctl restart cloudflared
   ```

Para actualizar, reemplaza los archivos en `/opt/hangman` y ejecuta `sudo systemctl restart hangman`.
