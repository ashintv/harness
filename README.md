# Rusk

A minimal AI agent CLI harness built from scratch in Rust, supporting OpenAI-compatible APIs, function/tool calling, and running from any directory.

## Features
- **Interactive CLI** — colored output (`colored`), blinking prompt, Markdown replies (`termimad`), ignores empty/whitespace input, and supports `exit` / `quit` / `Ctrl+D`
- **OpenAI-compatible provider** — blocking HTTP client (`reqwest`) with typed JSON request/response parsing (`serde` / `serde_json`)
- **Agent loop** — keeps conversation history, executes requested tools, sends results back to the model, and stops at `max_iter`
- **Built-in tools** (`trait Tool`):
  - `WeatherTool` — mock weather lookup
  - `ReadFile` — reads a file by relative path from `cwd`
  - `WriteFile` — creates/overwrites a file (auto-creates parent folders)
  - `Cwd` — returns the current working directory
  - `ShellTool` — runs a shell command in `cwd`
- **Split config** — `OpenAI` config (`API_KEY`, `BASE_URL`, `MODEL` loaded from the project's `.env` via `CARGO_MANIFEST_DIR`) and `Runtime` context (`cwd`)

## How It Works
```text
User input (ignores empty, exits on exit/quit/Ctrl+D)
  -> append Role::User to messages
  -> loop (up to max_iter):
       -> send messages + tool schemas to Provider::post()
       -> append Role::Assistant response (text and/or tool_calls)
       -> if tool_calls is non-empty:
            -> execute each matching tool with &Runtime
            -> append Role::Tool result (with matching tool_call_id)
            -> loop again so the model sees the result
       -> else:
            -> render final reply in CLI and stop inner loop
```

## Setup

### 1. Prerequisites
- Rust toolchain (`cargo`)
- An OpenAI-compatible API key (tested with NVIDIA Integrate API)

### 2. Environment variables
Create a `.env` file in the project root (and make sure it is in `.gitignore`):

```env
API_KEY=your_api_key_here
BASE_URL=https://integrate.api.nvidia.com/v1/chat/completions
MODEL=nvidia/nemotron-3-ultra-550b-a55b
```

`rusk` loads `.env` from the project root (`env!("CARGO_MANIFEST_DIR")`), so it finds your key even when launched from another directory.

### 3. Run locally
```bash
cargo run
```

### 4. Install globally (run `rusk` from any folder)
```bash
cargo install --path .
```

Make sure `~/.cargo/bin` is in your `PATH`:
```bash
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.zshrc
source ~/.zshrc
```

Then run from any directory:
```bash
cd path/to/your-project
rusk
```

To update the installed binary after code changes:
```bash
cargo install --path . --force
```

## Project Structure
| File | Responsibility |
| --- | --- |
| `src/main.rs` | Loads config, creates `Harness`, starts the CLI loop |
| `src/config.rs` | `OpenAI`, `Runtime` (`cwd`), and `Config` loader from `.env` |
| `src/cli.rs` | Greeting, colored status/error/tool logs, input prompt (`Option<String>`), Markdown rendering |
| `src/messages.rs` | `Role`, `Message`, `ApiResponse`, `Choice`, `ResponseMessage`, `ToolCall` |
| `src/provider.rs` | `Provider` trait and `OpenAi` HTTP implementation |
| `src/tools.rs` | `Tool` trait, `Schema`/`FunctionDef`, `WeatherTool`, `ReadFile`, `WriteFile`, `Cwd`, `ShellTool` |
| `src/harness.rs` | Main REPL loop, message history, tool dispatch, and `max_iter` guard |

## Adding a New Tool
1. Create a struct in `src/tools.rs` and implement `Tool`:
   - `name(&self) -> &str`
   - `description(&self) -> &str`
   - `parameters(&self) -> serde_json::Value` (JSON Schema)
   - `execute(&self, args: serde_json::Value, cfg: &Runtime) -> String`
2. Implement `new() -> Self` on your struct.
3. Register `Box::new(your_tool)` in the `tools` `Vec` inside `Harness::new()`.

## Dependencies
- `reqwest` (`blocking`, `json`) — HTTP requests
- `serde` (`derive`) & `serde_json` — JSON serialization/deserialization
- `dotenvy` — `.env` loading
- `colored` — terminal colors
- `termimad` — Markdown rendering in the terminal

## Next Ideas
- Safety guards (block `../` escapes and `.env` reads, confirm before `run_shell`)
- Loading spinner while waiting for the LLM response (`indicatif`)
- Streaming responses (`stream: true`)
- Conversation persistence / history (`rustyline`)
