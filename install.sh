#!/usr/bin/env bash
set -e

echo "🚀 Hikka v3 — Rust rewrite installer"
echo ""

# Check for Rust
if ! command -v cargo &>/dev/null; then
    echo "📦 Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

echo "📥 Cloning repository..."
if [ ! -d "hikka-rs" ]; then
    git clone https://github.com/hikariatama/Hikka hikka-rs
    cd hikka-rs
else
    cd hikka-rs
    git pull
fi

echo "🏗️  Building project (this may take a while)..."
cargo build --release

echo ""
echo "✅ Build complete!"
echo ""
echo "ℹ️  Настройка:"
echo "   1. Отредактируй config.json:"
echo "     - api_id (https://my.telegram.org)"
echo "     - api_hash"
echo "     - phone"
echo ""
echo "🚀 Запуск:"
echo "   cd hikka-rs && ./target/release/hikka"
echo ""
echo "📌 С токеном:"
echo "   ./target/release/hikka --bot-token \"YOUR_TOKEN_HERE\""
