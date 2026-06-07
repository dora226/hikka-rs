#!/data/data/com.termux/files/usr/bin/bash
# Hikka v3 — Termux setup script
# Run: bash termux.sh

set -e

echo "📱 Hikka v3 — Termux Setup"
echo ""

# Install dependencies
echo "📦 Installing packages..."
pkg update -y && pkg upgrade -y
pkg install -y rust git binutils python

# Clone and build
echo "📥 Setting up..."
cd ~
if [ ! -d "hikka" ]; then
    git clone https://github.com/hikariatama/Hikka hikka
    cd hikka
else
    cd hikka
    git pull
fi

echo "🏗️  Building (this will take a few minutes)..."
cargo build --release

echo ""
echo "✅ Готово!"
echo ""
echo "🚀 Запуск одной командой:"
echo "   cd ~/hikka && ./target/release/hikka --root --bot-token \"8085410883:AAF0AxQsNjO_9pJmVI51-eqeImznCrDPMsE\""
echo ""
echo "📝 Или с конфигом:"
echo "   cd ~/hikka && ./target/release/hikka --root"
