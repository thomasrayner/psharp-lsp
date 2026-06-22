# P# Language Server

A complete Language Server Protocol (LSP) implementation for P# shell language.

## Features

- Hover information
- Auto-completion for keywords and built-in functions
- Document synchronization
- Code navigation support

## Installation

```bash
cargo build --release
./target/release/psharp-lsp
```

## Usage with VSCode

See the VSCode extension in the psharp-vscode repository.

## Usage with Neovim

See the Neovim plugin in the psharp-nvim repository.

## Supported Features

- Text document synchronization
- Hover provider
- Completion provider
- Reference provider
- Definition provider

## Future Enhancements

- Semantic analysis
- Real-time diagnostics
- Symbol navigation
- Code formatting
- Rename refactoring
