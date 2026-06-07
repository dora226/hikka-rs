# ⚡ Hikka v3 — Rust rewrite

> **The most modern and secure Telegram userbot framework**  
> Originally by [@hikariatama](https://github.com/hikariatama)  
> Rewritten in Rust with cutting-edge architecture

## 🔥 Features

- **🚀 Blazing fast** — Compiled Rust, zero overhead
- **🛡️ Advanced security** — Granular permissions, blacklist, command-level ACL
- **🧩 WASM plugin system** — Modules compiled to WebAssembly, sandboxed and safe
- **💾 Smart backups** — Auto ZIP backups with DB + modules + pip packages
- **🌐 Web dashboard** — Real-time monitoring via modern web UI
- **📱 Cross-platform** — Termux, Docker, Podroid, bare metal
- **🔄 Hot-reload** — Swap modules without restart
- **🔌 Inline bot** — Interactive menus and buttons via @BotFather
- **📦 Built-in modules** — Help, Config, Security, Terminal, Eval, Info, Backup

## 🚀 Quick Start

### Termux (Android)
```bash
pkg update && pkg upgrade -y
pkg install rust git binutils python -y
git clone https://github.com/hikariatama/Hikka ~/hikka
cd ~/hikka
cargo build --release
./target/release/hikka --root --bot-token "TOKEN"
```

### Linux / WSL
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
git clone https://github.com/hikariatama/Hikka
cd Hikka
cargo build --release
./target/release/hikka --config config.json
```

### Podroid (Alpine)
```bash
apk add rust cargo git
git clone https://github.com/hikariatama/Hikka ~/hikka
cd ~/hikka
cargo build --release
./target/release/hikka --root --bot-token "TOKEN"
```

### Docker
```bash
docker build -t hikka .
docker run -it -v $(pwd)/data:/data hikka
```

## ⚙️ Configuration

Edit `config.json`:
```json
{
  "api_id": 12345,
  "api_hash": "your_api_hash",
  "phone": "+79001234567",
  "bot_token": "bot_token_from_botfather",
  "web_enabled": true,
  "web_port": 8080,
  "auto_backup_interval": 24
}
```

Or use environment variables:
```bash
API_ID=12345 API_HASH=abc BOT_TOKEN=token ./hikka --env
```

## 📦 Module System

Hikka v3 uses **WebAssembly (WASM)** for module isolation:

```rust
// Example module (Rust → WASM)
#[hikka::module]
fn my_command(ctx: &Context, args: &str) -> String {
    format!("Hello, {}!", args)
}
```

### Built-in Modules

| Module | Commands | Description |
|--------|----------|-------------|
| **Help** | `.help`, `.commands`, `.support` | Command documentation |
| **HerokuBackup** | `.backup`, `.restore`, `.localbackups` | Full ZIP backup/restore |
| **HerokuSecurity** | `.security`, `.addowner`, `.blacklist` | Access control |
| **HerokuSettings** | `.settings`, `.setprefix`, `.togglemod` | Bot configuration |
| **Terminal** | `.terminal`, `.sh`, `.bash`, `.python` | Shell execution |
| **HerokuInfo** | `.info`, `.sysinfo`, `.ping`, `.id` | System information |
| **Evaluator** | `.eval`, `.exec` | Code evaluation |

## 🔐 Security Architecture

- **5 permission levels**: Owner → Group Admin → Group Member → PM → Unrestricted
- **Blacklist system** with persistent storage
- **Command-level ACL** override
- **WASM sandboxing** — plugins run in isolated environment
- **Rate limiting** — API flood protection

## 🗄️ Backup System

Automatic ZIP backups with:
- Full database export (JSON)
- All installed modules (WASM/Python)
- Requirements list (pip freeze)
- Local storage with rotation
- One-command restore

## 📊 Web Dashboard

Real-time monitoring at `http://localhost:8080`:
- Module list with status
- Command browser with security levels
- System metrics
- Quick actions (restart, reload)

## 📜 License

**GNU AGPLv3** — Free Software Foundation

## 🙏 Credits

- [@hikariatama](https://github.com/hikariatama) — Original Hikka project
- [@coddrago](https://github.com/coddrago) — Heroku fork
- Telegram userbot community
