# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a **Perkins Brailler Simulator** - a desktop application that simulates the physical Perkins Brailler, a mechanical typewriter-like device used for writing braille. The app is built with:

- **Frontend**: Vue 3 (Composition API with `<script setup>` SFCs) + TypeScript + Vite
- **Desktop Framework**: Tauri 2.x (Rust backend for native desktop capabilities)
- **Package Manager**: pnpm

## Development Commands

### Frontend Development
```bash
pnpm dev              # Start Vite dev server on port 1420
pnpm build            # Type-check and build frontend for production
pnpm preview          # Preview production build locally
```

### Tauri Desktop App
```bash
pnpm tauri dev        # Run Tauri in development mode (spins up frontend dev server)
pnpm tauri build      # Build the desktop application for distribution
pnpm tauri <command>  # Run other Tauri CLI commands
```

### Type Checking
```bash
vue-tsc --noEmit      # Run TypeScript type checking without emitting files
```

## Architecture

### Frontend Structure (`src/`)
- `main.ts` - Vue app entry point
- `App.vue` - Root component (currently contains template greet form)
- `vite-env.d.ts` - TypeScript declarations for Vite + Vue SFCs

### Backend Structure (`src-tauri/`)
- `src/main.rs` - Entry point that calls `run()` from lib
- `src/lib.rs` - Tauri app setup with command handlers
  - Commands defined here with `#[tauri::command]` macro
  - Registered via `.invoke_handler(tauri::generate_handler![...])`
- `Cargo.toml` - Rust dependencies manifest
- `tauri.conf.json` - Tauri configuration (window size, build commands, bundle settings)

### Frontend-Backend Communication
Vue components call Rust commands using `invoke()` from `@tauri-apps/api/core`:
```ts
import { invoke } from "@tauri-apps/api/core";
const result = await invoke("command_name", { arg: value });
```

## Configuration Notes

- Vite dev server runs on **port 1420** (strict port enforced for Tauri)
- Vite ignores watching `src-tauri/` directory
- The dev server uses `clearScreen: false` to prevent obscuring Rust errors
- Tauri development automatically runs `pnpm dev` before starting
- TypeScript strict mode enabled with additional linting rules

## Adding New Tauri Commands

1. Define the function in `src-tauri/src/lib.rs` with `#[tauri::command]`
2. Add it to the `generate_handler!` macro in `run()`
3. Call from Vue using `invoke("command_name", { params })`

## **IMPORTANT**

Always check latest documentation of related dependencies using context7 MCP.
