# Rusk

A minimal AI agent CLI harness built from scratch in Rust, supporting OpenAI-compatible APIs and function/tool calling.

## Features
- **Interactive CLI** — colored output (`colored`), blinking prompt, and Markdown replies (`termimad`)
- **OpenAI-compatible provider** — blocking HTTP client (`reqwest`) with typed JSON request/response parsing (`serde` / `serde_json`)
- **Agent loop** — keeps conversation history, executes requested tools, sends results back to the model, and stops at `max_iter`
- **Extensible tool system** — define any tool by implementing `trait Tool` (comes with a mock `WeatherTool`)
- **Env configuration** — loads `API_KEY`, `BASE_URL`, and `MODEL` from `.env` (`dotenvy`)

## How It Works
```text
User input
  -> append Role::User to messages
  -> loop (up to max_iter):
       -> send messages + tool schemas to Provider::post()
       -> append Role::Assistant response (text and/or tool_calls)
       -> if tool_calls is non-empty:
            -> execute each matching tool in Harness.tools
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

### 3. Run
```bash
cargo run
```

Type a message at the `>` prompt and press Enter.

## Project Structure
| File | Responsibility |
| --- | --- |
| `src/main.rs` | Loads config, creates `Harness`, starts the CLI loop |
| `src/config.rs` | Reads `API_KEY`, `BASE_URL`, and `MODEL` from `.env` |
| `src/cli.rs` | Greeting, colored status/error/tool logs, input prompt, Markdown rendering |
| `src/messages.rs` | `Role`, `Message`, `ApiResponse`, `Choice`, `ResponseMessage`, `ToolCall` |
| `src/provider.rs` | `Provider` trait and `OpenAi` HTTP implementation |
| `src/tools.rs` | `Tool` trait, OpenAI `Schema`/`FunctionDef`, and mock `WeatherTool` |
| `src/harness.rs` | Main REPL loop, message history, tool dispatch, and `max_iter` guard |

## Adding a New Tool
1. Create a struct in `src/tools.rs` and implement `Tool`:
   - `name(&self) -> &str`
   - `description(&self) -> &str`
   - `parameters(&self) -> serde_json::Value` (JSON Schema)
   - `execute(&self, args: serde_json::Value) -> String`
2. Implement `new() -> Self` on your struct.
3. Register `Box::new(your_tool)` in the `tools` `Vec` inside `Harness::new()`.

## Dependencies
- `reqwest` (`blocking`, `json`) — HTTP requests
- `serde` (`derive`) & `serde_json` — JSON serialization/deserialization
- `dotenvy` — `.env` loading
- `colored` — terminal colors
- `termimad` — Markdown rendering in the terminal

## Next Ideas
- Exit command (`exit` / `quit`) and ignoring empty input
- Loading spinner while waiting for the LLM response (`indicatif`)
- Real tools (file reader, shell command, web search, calculator)
- Streaming responses (`stream: true`)
