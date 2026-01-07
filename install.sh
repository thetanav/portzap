#!/bin/bash

# PortZap Installer
# Installs the binary to /usr/local/bin

BINARY_NAME="portzap"
BUILD_PATH="./target/release/$BINARY_NAME"
INSTALL_DIR="/usr/local/bin"

echo "⚡ Installing PortZap..."

# Check if we have a built binary, otherwise look for current dir binary
if [ -f "$BUILD_PATH" ]; then
    SOURCE_PATH="$BUILD_PATH"
elif [ -f "./$BINARY_NAME" ]; then
    SOURCE_PATH="./$BINARY_NAME"
else
    echo "❌ Error: Could not find compiled binary."
    echo "   Please run 'cargo build --release' first, or place the 'portzap' binary in this directory."
    exit 1
fi

echo "   Found binary at: $SOURCE_PATH"

# Check for sudo/root permissions
if [ "$EUID" -ne 0 ]; then
    echo "   Requesting sudo permissions to move binary to $INSTALL_DIR"
    sudo cp "$SOURCE_PATH" "$INSTALL_DIR/$BINARY_NAME"
else
    cp "$SOURCE_PATH" "$INSTALL_DIR/$BINARY_NAME"
fi

if [ $? -eq 0 ]; then
    echo "✅ Success! PortZap installed to $INSTALL_DIR/$BINARY_NAME"
    echo "   Run it by typing: $BINARY_NAME"
else
    echo "❌ Failed to install."
fi
