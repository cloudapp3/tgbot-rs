# tgbot-rs

[English](../../README.md) | [简体中文](./README.zh-CN.md) | [Español](./README.es.md) | [日本語](./README.ja.md)

SDK fuertemente tipado para la Bot API de Telegram en Rust — el proyecto
hermano en Rust de [cloudapp3/tgbot](https://github.com/cloudapp3/tgbot) (Go).
Ambos se generan desde una misma pipeline que sigue la documentación oficial
de la Bot API, por lo que ambos lenguajes se mantienen alineados al mismo
nivel de API.

> **Estado:** `types` / `methods` cubren la **Bot API 10.3** (24 de agosto de
> 2026) con 400 tipos, 185 métodos, subidas multipart RFC 7578 en memoria y
> descargas `getFile` por streaming. `tgbot-ext` incluye grupos de handlers con
> prioridad, middleware, dispatch acotado, long polling, webhook
> `AckAfterEnqueue`, transporte de reintentos y mock sin puertos.

## Instalación

```toml
[dependencies]
tgbot-rs = { git = "https://github.com/cloudapp3/tgbot-rs", features = ["http"] }
tgbot-ext = { git = "https://github.com/cloudapp3/tgbot-rs" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

La compilación por defecto no arrastra ninguna pila HTTP; la feature `http`
activa el transporte integrado de `reqwest` + rustls. Hay un lanzamiento en
crates.io planificado — hasta entonces, depende del repositorio git como
arriba.

## Inicio rápido

```rust
use tgbot_rs::methods::SendMessageParams;
use tgbot_rs::{Bot, ChatId};

#[tokio::main]
async fn main() -> Result<(), tgbot_rs::Error> {
    let bot = Bot::new("BOT_TOKEN")?;

    let me = bot.get_me(&Default::default()).await?;
    println!("hello, I am {}", me.first_name);

    bot.send_message(&SendMessageParams::new(ChatId::from(123_456i64), "Hello!"))
        .await?;
    Ok(())
}
```

Todos los envoltorios generados confluyen en [`Bot::call`], de modo que el
mapeo de errores permanece centralizado. Las respuestas 429 se presentan como
`Error::RateLimited` llevando el `retry_after` de Telegram, y
`tgbot_ext::RetryTransport` ofrece reintentos selectivos listos para usar.

## Principios de diseño

La misma ética que el SDK de Go, traducida a modismos de Rust:

- **Núcleo generado** — los módulos `types` / `methods` se emiten desde la
  instantánea de la documentación, nunca se mantienen a mano.
- **Compilación ligera por defecto** — sin pila HTTP por defecto; actívala con
  la feature `http` (`reqwest` + rustls), o conecta tu propio [`Transport`].
- **Uniones tipadas** — `ChatId` y compañía decodifican ambas formas del wire;
  las uniones complejas se mapean a enums de serde.
- **Errores estructurados** — las respuestas 429 se presentan como
  `Error::RateLimited` llevando el `retry_after` de Telegram.
- **Instantáneas gobernadas** — el mismo manifiesto legible por máquinas +
  verificaciones de hash que en Go, más `cargo-semver-checks` para el desvío
  de la API pública.

## En producción

- **[vmbot-rs](https://github.com/cloudapp3/vmbot-rs)** — Bot anti-spam para grupos de Telegram sin captcha en un solo binario Rust (hermano en Go: [cloudapp3/vmbot](https://github.com/cloudapp3/vmbot)).
- **[VPSHub](https://vpshub.bestcheapvps.org)** — Alertas de stock VPS en tiempo real y proxy en streaming de tarjetas benchmark vía `Bot::download_file_stream`.
- **[KKTT News](https://kktt.net/en-US/news/)** — Resúmenes automatizados de noticias de IA e infraestructura en canales de Telegram.

## Estructura del workspace

| Ruta | Propósito |
|---|---|
| `crates/core` | crate `tgbot-rs`: cliente, frontera de transporte, errores, uniones manuales |
| `crates/ext` | crate `tgbot-ext`: grupos de handlers, middleware, dispatch limitado, polling y webhook |
| `tools/codegen` | emisor en Rust que consume el IR compartido de apigen |

## Desarrollo

```bash
cargo check --workspace
cargo test --workspace --all-features
cargo bench -p tgbot-rs   # microbenchmarks de códec
```

## Licencia

MIT, igual que [cloudapp3/tgbot](https://github.com/cloudapp3/tgbot).
Sin afiliación ni respaldo por parte de Telegram.
