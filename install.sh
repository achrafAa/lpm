#!/bin/bash

set -e

LPM_INSTALL_DIR="${LPM_INSTALL_DIR:-$HOME/.lpm/bin}"
LPM_REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "Installing LPM..."

echo "Building LPM..."
cd "$LPM_REPO_DIR"
cargo build --release

echo "Creating installation directory: $LPM_INSTALL_DIR"
mkdir -p "$LPM_INSTALL_DIR"

echo "Copying lpm binary..."
if [ -f "$LPM_INSTALL_DIR/lpm" ]; then
    echo "  Updating existing installation..."
fi
cp "$LPM_REPO_DIR/target/release/lpm" "$LPM_INSTALL_DIR/lpm"

echo "Setting up LPM directory structure..."
mkdir -p "$HOME/.lpm/recipes"
if [ -d "$LPM_REPO_DIR/recipes" ]; then
    echo "Copying sample recipes..."
    cp -r "$LPM_REPO_DIR/recipes"/* "$HOME/.lpm/recipes/" 2>/dev/null || true
fi

echo "Setting up PATH..."

detect_shell() {
    if [ -n "$ZSH_VERSION" ]; then
        echo "zsh"
    elif [ -n "$BASH_VERSION" ]; then
        echo "bash"
    elif [ -n "$FISH_VERSION" ]; then
        echo "fish"
    else
        echo "unknown"
    fi
}

SHELL_NAME=$(detect_shell)
SHELL_CONFIG=""

case "$SHELL_NAME" in
    zsh)
        SHELL_CONFIG="$HOME/.zshrc"
        ;;
    bash)
        if [ -f "$HOME/.bash_profile" ]; then
            SHELL_CONFIG="$HOME/.bash_profile"
        else
            SHELL_CONFIG="$HOME/.bashrc"
        fi
        ;;
    fish)
        SHELL_CONFIG="$HOME/.config/fish/config.fish"
        mkdir -p "$HOME/.config/fish"
        ;;
    *)
        echo "Warning: Unknown shell. Please manually add $LPM_INSTALL_DIR to your PATH"
        exit 0
        ;;
esac

if [ -z "$SHELL_CONFIG" ]; then
    echo "Warning: Could not determine shell config file"
    exit 0
fi

PATH_LINE="export PATH=\"\$PATH:$LPM_INSTALL_DIR\""

if grep -q "$LPM_INSTALL_DIR" "$SHELL_CONFIG" 2>/dev/null; then
    echo "PATH already configured in $SHELL_CONFIG"
else
    echo "" >> "$SHELL_CONFIG"
    echo "# LPM" >> "$SHELL_CONFIG"
    echo "$PATH_LINE" >> "$SHELL_CONFIG"
    echo "Added LPM to PATH in $SHELL_CONFIG"
fi

export PATH="$PATH:$LPM_INSTALL_DIR"

echo ""
echo "Installation complete!"
echo ""
echo "To start using LPM, run:"
echo "  source $SHELL_CONFIG"
echo ""
echo "Or open a new terminal window."
echo ""
echo "Verify installation with:"
echo "  lpm --help"

