//! The tools an AI assistant sees, and how each one maps to CanvasStudio commands.
use crate::pipe::Studio;
use serde_json::{json, Value};

pub const INSTRUCTIONS: &str = "Draws in the CanvasStudio window that the user has open. Call canvasstudio_guide once before writing scripts, look at the canvas with canvasstudio_view before and after drawing, and draw on new layers so the user's own work stays intact. Every script is one undo step for the user.";

fn tool(name: &str, title: &str, about: &str, input: Value, read_only: bool, destructive: bool, idempotent: bool) -> Value {
    json!({ "name": name, "title": title, "description": about, "inputSchema": input,
        "annotations": { "title": title, "readOnlyHint": read_only, "destructiveHint": destructive, "idempotentHint": idempotent, "openWorldHint": false } })
}
fn object(properties: Value, required: &[&str]) -> Value {
    json!({ "type": "object", "properties": properties, "required": required, "additionalProperties": false })
}
pub fn list() -> Value {
    let nothing = json!({ "type": "object", "additionalProperties": false });
    json!([
        tool("canvasstudio_guide", "Read the scripting guide", "Returns every drawing command with its options, plus an example. Read this once before the first canvasstudio_run_script.", nothing.clone(), true, false, true),
        tool("canvasstudio_canvas_info", "Read canvas and layers", "Returns the canvas size, colors, selection, and active layer, and all layers from bottom to top with their ids and settings.", nothing, true, false, true),
        tool("canvasstudio_view", "Look at the canvas", "Returns the finished picture as an image. Pass x, y, w, and h together to look at one area more closely.", object(json!({
            "max": { "type": "integer", "minimum": 64, "maximum": 2048, "default": 1024, "description": "Longest side of the returned image in pixels." },
            "x": { "type": "number", "description": "Left edge of the area, in canvas pixels." }, "y": { "type": "number", "description": "Top edge of the area." },
            "w": { "type": "number", "exclusiveMinimum": 0, "description": "Width of the area." }, "h": { "type": "number", "exclusiveMinimum": 0, "description": "Height of the area." }
        }), &[]), true, false, true),
        tool("canvasstudio_run_script", "Draw with a script", "Runs a Rhai script that draws on the canvas: brush strokes, shapes, text, SVG, layers, selections, and filters. The whole script is one undo step. If it fails, nothing changes and the error names the line. Scripts longer than 90 seconds are stopped. Returns the value of the last expression and anything printed.", object(json!({
            "code": { "type": "string", "description": "Rhai code, for example: add_layer(#{name: \"Sun\"}); ellipse(#{x: 80, y: 80, w: 200, h: 200, fill: \"#ffcc33\"});" },
            "name": { "type": "string", "maxLength": 60, "description": "Short label for the user's undo history, such as \"Draw the sun\"." }
        }), &["code"]), false, true, false),
        tool("canvasstudio_undo", "Undo", "Undoes the latest steps on the canvas. This can also undo the user's own steps, so only undo as many as you made.", object(json!({
            "steps": { "type": "integer", "minimum": 1, "maximum": 20, "default": 1 }
        }), &[]), false, true, false),
        tool("canvasstudio_export", "Export the picture", "Saves the picture to the CanvasStudio folder inside the user's Pictures folder and returns the path. Existing files are never overwritten.", object(json!({
            "name": { "type": "string", "description": "File name without extension. The default is the name of the picture." },
            "format": { "type": "string", "enum": ["png", "jpg", "webp", "psd"], "default": "png" },
            "scale": { "type": "number", "minimum": 10, "maximum": 200, "default": 100, "description": "Size in percent." }
        }), &[]), false, false, false),
        tool("canvasstudio_new_canvas", "Start a new canvas", "Replaces the open picture with an empty canvas. Refused while the open picture has unsaved changes.", object(json!({
            "width": { "type": "integer", "minimum": 1, "maximum": 12000 }, "height": { "type": "integer", "minimum": 1, "maximum": 12000 },
            "dpi": { "type": "integer", "minimum": 30, "maximum": 1200, "default": 300 }
        }), &["width", "height"]), false, true, false),
    ])
}
fn text(s: impl Into<String>) -> Value {
    json!([{ "type": "text", "text": s.into() }])
}
/// Runs a tool. `None` means there is no tool with that name.
pub fn call(studio: &mut Studio, who: &str, name: &str, args: &Value) -> Option<Result<Value, String>> {
    let args = if args.is_null() { json!({}) } else { args.clone() };
    let mut run = |call: &str, args: Value| studio.call(who, call, args);
    Some(match name {
        "canvasstudio_guide" => run("guide", json!({})).map(|v| text(v.as_str().unwrap_or_default())),
        "canvasstudio_canvas_info" => run("canvas", json!({})).and_then(|c| Ok(text(json!({ "canvas": c, "layers": run("layers", json!({}))? }).to_string()))),
        "canvasstudio_view" => run("image", args).map(|v| json!([
            { "type": "image", "data": v["png"], "mimeType": "image/png" },
            { "type": "text", "text": format!("Canvas area [x, y, w, h] = {}, shown at {} x {} pixels.", v["area"], v["width"], v["height"]) }
        ])),
        "canvasstudio_run_script" => run("run_script", args).map(|v| {
            let mut out = String::from("Done.");
            if !v["value"].is_null() {
                out += &format!("\nReturned: {}", v["value"]);
            }
            if let Some(lines) = v["print"].as_array().filter(|l| !l.is_empty()) {
                out += "\nPrinted:";
                for line in lines {
                    out += "\n";
                    out += line.as_str().unwrap_or_default();
                }
            }
            text(out)
        }),
        "canvasstudio_undo" => {
            let steps = args["steps"].as_u64().unwrap_or(1).clamp(1, 20);
            let mut done = 0;
            let mut last = Ok(());
            while done < steps && last.is_ok() {
                last = run("undo", json!({})).map(|_| done += 1);
            }
            match last {
                Err(e) if done == 0 => Err(e),
                _ => Ok(text(format!("Undid {done} step{}.", if done == 1 { "" } else { "s" }))),
            }
        }
        "canvasstudio_export" => run("export", args).map(|v| text(format!("Saved to {}", v["path"].as_str().unwrap_or("?")))),
        "canvasstudio_new_canvas" => run("new_canvas", args).map(|_| text("The new canvas is open.")),
        _ => return None,
    })
}
