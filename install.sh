#!/bin/bash

# PortZap Web Installer
# Installs PortZap directly from GitHub

BINARY_NAME="portzap"
INSTALL_DIR="/usr/local/bin"
REPO_URL="https://raw.githubusercontent.com/thetanav/portzap/refs/heads/main"
BINARY_URL="$REPO_URL/dist/portzap"

echo "⚡ PortZap Installer"
echo "-------------------"

# Check for curl or wget
if command -v curl >/dev/null 2>&1; then
    DOWNLOAD_CMD="curl -sSL -o"
elif command -v wget >/dev/null 2>&1; then
    DOWNLOAD_CMD="wget -q -O"
else
    echo "❌ Error: Neither 'curl' nor 'wget' found. Please install one to continue."
    exit 1
fi

echo "📥 Downloading binary..."
$DOWNLOAD_CMD "$BINARY_NAME" "$BINARY_URL"

if [ $? -ne 0 ] || [ ! -s "$BINARY_NAME" ]; then
    echo "❌ Error: Failed to download binary from $BINARY_URL"
    exit 1
fi

chmod +x "$BINARY_NAME"

echo "🚀 Installing to $INSTALL_DIR..."

# Move to install dir
if [ "$EUID" -ne 0 ]; then
    if command -v sudo >/dev/null 2>&1; then
        echo "   (Requesting sudo permissions)"
        sudo mv "$BINARY_NAME" "$INSTALL_DIR/$BINARY_NAME"
    else
        echo "❌ Error: Root permissions required but 'sudo' not found."
        exit 1
    fi
else
    mv "$BINARY_NAME" "$INSTALL_DIR/$BINARY_NAME"
fi

if [ $? -eq 0 ]; then
    echo "✅ Success! PortZap is now installed."
    echo "   Type 'portzap' to start."
else
    echo "❌ Error: Failed to move binary to $INSTALL_DIR."
    exit 1
fi
