# PortZap ⚡

**PortZap** is a blazing fast, lightweight, and interactive command-line tool to manage your system's open ports and processes. Built with **Rust**, it offers instant startup, minimal memory footprint (~750KB), and robust system-level control without requiring a heavy runtime like Node.js or Python.

## ✨ Features

- **🚀 Blazing Fast**: Written in Rust using native Linux system calls.
- **🔍 Fuzzy Search**: Press `/` to instantly filter by Process Name, PID, Port, or Protocol.
- **📊 Sorting**: Press `Tab` to cycle sorting by Port, PID, or Name.
- **🛡️ Safety First**: System ports (< 1024) are hidden by default. Killing them requires explicit confirmation.
- **🎨 Inline UI**: Minimalist interface that sits inline with your terminal history (using `ratatui`).
- **🪶 Tiny Binary**: Optimized release binary is less than **700KB**.

## 📥 Installation

### Option 1: Quick Install (No Rust Required)

If you do not have Rust installed, you can simply download the pre-compiled binary and move it to your system path.

1.  **Download** the `portzap` binary for your architecture (Linux x86_64).
2.  **Make it executable**:
    ```bash
    chmod +x portzap
    ```
3.  **Install it** (move to `/usr/local/bin`):
    ```bash
    sudo mv portzap /usr/local/bin/
    ```

**Alternatively**, use the provided install script if you have the project folder:

```bash
sudo ./install.sh
```

### Option 2: Build from Source (Requires Rust)

If you have `cargo` installed:

```bash
# Clone the repository
git clone https://github.com/yourusername/portzap.git
cd portzap

# Build release binary
cargo build --release

# Install locally
sudo cp target/release/portzap /usr/local/bin/
```

## 🎮 Usage

Run the tool by typing:

```bash
portzap
```

### Keybindings

| Key              | Action                                      |
| :--------------- | :------------------------------------------ |
| **`↑` / `↓`**    | Navigate the list                           |
| **`/`**          | **Search** (Fuzzy match Name, PID, Port)    |
| **`Tab`**        | **Sort** (Cycle: Port → PID → Name)         |
| **`d`**          | **Kill** selected process                   |
| **`s`**          | Toggle **System Ports** (< 1024) visibility |
| **`r`**          | **Refresh** the list                        |
| **`q`** or `Esc` | Quit                                        |

## 🛠️ Architecture

PortZap is built on a robust Rust stack:

- **[Ratatui](https://github.com/ratatui-org/ratatui)**: For the rich terminal user interface.
- **[Procfs](https://github.com/eminence/procfs-core)** & **[Sysinfo](https://github.com/GuillaumeGomez/sysinfo)**: For direct, low-overhead system querying.
- **[Fuzzy-Matcher](https://github.com/lotabout/fuzzy-matcher)**: For the "Sublime Text"-like search experience.

## ❓ Why Rust?

Unlike tools built with Bun, Node.js, or Python, PortZap:

1.  **Has 0 Runtime Dependencies**: No need to install `node`, `bun`, or `python` on the target machine.
2.  **Is Tiny**: ~750KB vs ~90MB (Bun executable).
3.  **Is Safe**: Rust's ownership model prevents common memory bugs.

## 📄 License

MIT
