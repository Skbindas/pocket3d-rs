# Quick MCP Server Setup — Connect `pocket3d-rs` to Any AI Agent

`pocket3d` ships with a **zero-dependency stdio JSON-RPC 2.0 MCP server** (`pocket3d mcp`). Replace `/path/to/pocket3d` with your binary location (or just `pocket3d` if it is on `PATH`).

### Tools Exposed
| Tool | Purpose |
|---|---|
| `pocket3d_spec` | Return the compact v0.3.0 Pipe DSL reference |
| `pocket3d_eval` | Eval `.pipe`, check topology, export `.glb`, `.stl`, `.obj`, `.step` (AP214 CAD), or `.json` (Three.js/Remotion manifest) |
| `pocket3d_render` | Multi-core BVH path trace with A-Trous denoising & bloom to `.png`, `.y4m`, or `.mp4` |
| `pocket3d_inspect` | JSON topology diagnostics (`V`, `F`, `WT`, `NM`, `B`, `S`, `g`, `vol`, `area`, `bbox`, `warnings`) |
| `pocket3d_ik_solve` | 2-bone FABRIK inverse-kinematics solver for 3D joints |

---

## 1. Claude Code (Anthropic)

```bash
claude mcp add pocket3d -- /path/to/pocket3d mcp
```

Or in `.mcp.json`:

```json
{
  "mcpServers": {
    "pocket3d": {
      "command": "pocket3d",
      "args": ["mcp"]
    }
  }
}
```

## 2. OpenAI Codex CLI

Add to `~/.codex/config.toml`:

```toml
[mcp_servers.pocket3d]
command = "pocket3d"
args = ["mcp"]
```

## 3. Gemini CLI (Google)

Add to `~/.gemini/settings.json`:

```json
{
  "mcpServers": {
    "pocket3d": {
      "command": "/path/to/pocket3d",
      "args": ["mcp"]
    }
  }
}
```

## 4. Cursor IDE

Add to `~/.cursor/mcp.json` (or `.cursor/mcp.json` in project):

```json
{
  "mcpServers": {
    "pocket3d": {
      "command": "pocket3d",
      "args": ["mcp"]
    }
  }
}
```

## 5. Google Antigravity

Add to `mcp_config.json`:

```json
{
  "mcpServers": {
    "pocket3d": {
      "command": "/path/to/pocket3d",
      "args": ["mcp"]
    }
  }
}
```

## 6. VS Code / Cline / Roo Code / Any Generic MCP Client

Standard stdio transport configuration:

```json
{
  "command": "pocket3d",
  "args": ["mcp"],
  "transport": "stdio"
}
```

## Smoke Test (Verify MCP Locally)

```bash
printf '%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
  | pocket3d mcp
```
