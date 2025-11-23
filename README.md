# LPM - User-Local Package Manager for macOS

LPM is a proof-of-concept package manager for macOS that installs packages in the user's home directory without requiring sudo.

## Features

- Per-user package installation to `~/.lpm/`
- Binary package installation with SHA256 verification
- Recipe-based package management
- SQLite database for tracking installed packages
- Simple CLI interface

## Installation

### Quick Install (Recommended)

Install LPM with a single command:

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/yourusername/LPM/main/lpm/install.sh)"
```

Or if you have the repository locally:

```bash
cd lpm
./install.sh
```

The installation script will:
- Build LPM (if not already built)
- Install the binary to `~/.lpm/bin/`
- Automatically add `~/.lpm/bin` to your PATH in your shell config file
- Set up the LPM directory structure

After installation, reload your shell or open a new terminal:

```bash
source ~/.zshrc  # or source ~/.bashrc
```

### Manual Installation

If you prefer to install manually:

```bash
# Build LPM
cd lpm
cargo build --release

# Copy to a directory in your PATH
mkdir -p ~/.lpm/bin
cp target/release/lpm ~/.lpm/bin/lpm

# Add to PATH (add to ~/.zshrc or ~/.bashrc)
echo 'export PATH="$PATH:$HOME/.lpm/bin"' >> ~/.zshrc
source ~/.zshrc
```

### Verify Installation

After installation, verify it works:

```bash
lpm --help
```

## Usage

### Install a package

```bash
lpm install <package-name>
```

Packages are installed from recipe files in `~/.lpm/recipes/` or `lpm/recipes/` (for development).

### List installed packages

```bash
lpm list
```

### Search for recipes

```bash
lpm search <query>
```

## Development Setup

1. Clone the repository
2. Build with `cargo build`
3. Copy sample recipes to `~/.lpm/recipes/` or use the ones in `lpm/recipes/`

## Project Structure

```
lpm/
├── src/
│   ├── main.rs          # CLI entry point
│   ├── cli/             # Command definitions
│   ├── config/          # Configuration management
│   ├── database/        # SQLite operations
│   ├── recipe/          # Recipe parsing
│   ├── package/         # Installation logic
│   └── download/       # HTTP download utilities
├── recipes/             # Sample recipe files
└── Cargo.toml
```

## Notes

This is a proof-of-concept implementation. For production use, additional features would be needed:
- Proper binary patching for dynamic libraries
- Dependency resolution
- Recipe repository management
- Better error handling and rollback
- Progress reporting

