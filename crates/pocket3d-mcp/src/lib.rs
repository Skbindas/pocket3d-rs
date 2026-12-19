//! Zero-dependency stdio JSON-RPC 2.0 MCP server exposing 4 compact tools:
//!   - `pocket3d_spec`    — Returns the compact Pipe DSL reference.
//!   - `pocket3d_eval`    — Evaluates a `.pipe` script, runs topology checks, optionally exports `.glb`/`.stl`/`.obj`.
//!   - `pocket3d_render`  — Renders a `.pipe` scene via multi-core BVH path tracing to `.png`.
//!   - `pocket3d_inspect` — Returns JSON topology diagnostics + near-miss gap warnings.

use std::io::{self, BufRead, Write};
use std::path::Path;

use pocket3d_core::{check_near_misses, export_glb, export_obj, export_stl, inspect_part};
use pocket3d_lang::{eval_script, EvalContext, SPEC_TEXT};
use pocket3d_render::{render_scene, write_png};

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

/// Extract a JSON string value for `"key":"..."` (supports basic escapes).
fn extract_str(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    let val = rest[colon + 1..].trim_start();
    if !val.starts_with('"') {
        return None;
    }
    let mut chars = val[1..].chars();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(x) => out.push(x),
                None => break,
            }
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}

/// Extract a raw JSON integer/number value for `"key":123`.
fn extract_num(json: &str, key: &str) -> Option<f64> {
    let needle = format!("\"{}\"", key);
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    let val = rest[colon + 1..].trim_start();
    let end = val
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(val.len());
    val[..end].parse::<f64>().ok()
}

fn extract_id(json: &str) -> String {
    if let Some(s) = extract_str(json, "id") {
        return format!("\"{}\"", json_escape(&s));
    }
    if let Some(n) = extract_num(json, "id") {
        return format!("{}", n as i64);
    }
    "null".to_string()
}

fn send_result(out: &mut impl Write, id: &str, result_json: &str) -> io::Result<()> {
    writeln!(out, "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}", id, result_json)?;
    out.flush()
}

fn send_tool_text(out: &mut impl Write, id: &str, text: &str, is_error: bool) -> io::Result<()> {
    send_result(
        out,
        id,
        &format!(
            "{{\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}}],\"isError\":{}}}",
            json_escape(text),
            is_error
        ),
    )
}

fn tools_list_json() -> &'static str {
    concat!(
        "{\"tools\":[",
        "{\"name\":\"pocket3d_spec\",\"description\":\"Return the pocket3d-rs Pipe DSL specification.\",\"inputSchema\":{\"type\":\"object\",\"properties\":{}}},",
        "{\"name\":\"pocket3d_eval\",\"description\":\"Evaluate a Pipe DSL script, verify topology, and optionally export .glb/.stl/.obj.\",\"inputSchema\":{\"type\":\"object\",\"required\":[\"script\"],\"properties\":{\"script\":{\"type\":\"string\"},\"out\":{\"type\":\"string\"}}}},",
        "{\"name\":\"pocket3d_render\",\"description\":\"Path-trace a Pipe DSL scene on all CPU cores to a PNG file.\",\"inputSchema\":{\"type\":\"object\",\"required\":[\"script\",\"out\"],\"properties\":{\"script\":{\"type\":\"string\"},\"out\":{\"type\":\"string\"},\"width\":{\"type\":\"integer\"},\"height\":{\"type\":\"integer\"},\"samples\":{\"type\":\"integer\"}}}},",
        "{\"name\":\"pocket3d_inspect\",\"description\":\"Return JSON topology diagnostics (WT, NM, B, g, vol, bbox, near-misses) for a Pipe DSL script.\",\"inputSchema\":{\"type\":\"object\",\"required\":[\"script\"],\"properties\":{\"script\":{\"type\":\"string\"}}}}",
        "]}"
    )
}

fn format_inspection(script: &str) -> Result<String, String> {
    let scene = eval_script(script, &EvalContext::default())?;
    let reports: Vec<String> = scene.parts.iter().map(|p| inspect_part(p).to_json()).collect();
    let warnings: Vec<String> = check_near_misses(&scene.parts, 0.05)
        .into_iter()
        .map(|w| format!("\"{}\"", json_escape(&w.warning_line())))
        .collect();
    Ok(format!(
        "{{\"ok\":true,\"parts\":[{}],\"warnings\":[{}]}}",
        reports.join(","),
        warnings.join(",")
    ))
}

pub fn run_stdio_server() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line_res in stdin.lock().lines() {
        let line = line_res?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let method = extract_str(trimmed, "method").unwrap_or_default();
        let id = extract_id(trimmed);

        match method.as_str() {
            "initialize" => {
                send_result(
                    &mut stdout,
                    &id,
                    "{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{\"tools\":{}},\"serverInfo\":{\"name\":\"pocket3d-rs\",\"version\":\"0.2.0\"}}",
                )?;
            }
            "notifications/initialized" => {}
            "ping" => send_result(&mut stdout, &id, "{}")?,
            "tools/list" => send_result(&mut stdout, &id, tools_list_json())?,
            "tools/call" => {
                let tool = extract_str(trimmed, "name").unwrap_or_default();
                match tool.as_str() {
                    "pocket3d_spec" => send_tool_text(&mut stdout, &id, SPEC_TEXT, false)?,
                    "pocket3d_inspect" => {
                        let script = extract_str(trimmed, "script").unwrap_or_default();
                        match format_inspection(&script) {
                            Ok(j) => send_tool_text(&mut stdout, &id, &j, false)?,
                            Err(e) => send_tool_text(&mut stdout, &id, &e, true)?,
                        }
                    }
                    "pocket3d_eval" => {
                        let script = extract_str(trimmed, "script").unwrap_or_default();
                        let out_path = extract_str(trimmed, "out");
                        match eval_script(&script, &EvalContext::default()) {
                            Ok(scene) => {
                                let mut lines: Vec<String> = Vec::new();
                                if let Some(ref op) = out_path {
                                    let p = Path::new(op);
                                    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                                    let res = match ext.as_str() {
                                        "stl" => export_stl(&scene.parts, p),
                                        "obj" => export_obj(&scene.parts, p),
                                        _ => export_glb(&scene.parts, p),
                                    };
                                    if let Err(e) = res {
                                        send_tool_text(&mut stdout, &id, &format!("export failed: {}", e), true)?;
                                        continue;
                                    }
                                    lines.push(format!("exported: {}", op));
                                }
                                for w in check_near_misses(&scene.parts, 0.05) {
                                    lines.push(w.warning_line());
                                }
                                for part in &scene.parts {
                                    lines.push(inspect_part(part).summary_line());
                                }
                                send_tool_text(&mut stdout, &id, &lines.join("\n"), false)?;
                            }
                            Err(e) => send_tool_text(&mut stdout, &id, &e, true)?,
                        }
                    }
                    "pocket3d_render" => {
                        let script = extract_str(trimmed, "script").unwrap_or_default();
                        let out_path = extract_str(trimmed, "out").unwrap_or_else(|| "render.png".to_string());
                        match eval_script(&script, &EvalContext::default()) {
                            Ok(scene) => {
                                let w = extract_num(trimmed, "width").map(|v| v as u32).unwrap_or(scene.render.width);
                                let h = extract_num(trimmed, "height").map(|v| v as u32).unwrap_or(scene.render.height);
                                let spp = extract_num(trimmed, "samples").map(|v| v as u32).unwrap_or(scene.render.samples);
                                let fb = render_scene(&scene, w, h, spp);
                                match write_png(&fb, Path::new(&out_path)) {
                                    Ok(()) => send_tool_text(
                                        &mut stdout,
                                        &id,
                                        &format!("rendered {}x{} ({} spp) -> {}", w, h, spp, out_path),
                                        false,
                                    )?,
                                    Err(e) => send_tool_text(&mut stdout, &id, &format!("write png failed: {}", e), true)?,
                                }
                            }
                            Err(e) => send_tool_text(&mut stdout, &id, &e, true)?,
                        }
                    }
                    _ => send_tool_text(&mut stdout, &id, &format!("unknown tool '{}'", tool), true)?,
                }
            }
            _ => {
                if id != "null" {
                    writeln!(
                        stdout,
                        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"error\":{{\"code\":-32601,\"message\":\"method not found\"}}}}",
                        id
                    )?;
                    stdout.flush()?;
                }
            }
        }
    }
    Ok(())
}
