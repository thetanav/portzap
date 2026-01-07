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



### 🚀 One-Line Install (Recommended)



Run this command in your terminal to instantly download and install PortZap:



```bash

curl -sSL https://raw.githubusercontent.com/thetanav/portzap/refs/heads/main/install.sh | sudo bash

```



*This works on any Linux x86_64 system. No Rust, Node, or Bun required.*



### Manual Download

1. Download the `portzap` binary from the `dist/` folder.

2. `chmod +x portzap`

3. `sudo mv portzap /usr/local/bin/`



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
