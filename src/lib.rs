//! Arrange Screen Recorder: the order of the Record tab's blocks and which tab comes first, the saved recordings as cards or rows with the details you choose, folders by day or file type, and whether opening a recording plays it in the panel or in the video popup.
//! Tenko keeps every recording, the recorder and its permissions, the capture settings and the player. Changing the layout never starts, pauses or stops a recording, reads the library again or plays a file.
use tenko_layout_sdk::bindings;

fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "inspect" => &["largest", "newest", "name"],
        "story" => &["oldest", "newest", "name"],
        _ => &["newest", "oldest", "name", "largest"],
    }
}

// One Screen Recorder. Tenko draws every block and every recording from its
// own records and runs every control.
struct View {
    // The sections, in order, each at most once: "status" (the state, the
    // timer, New recording, Pause and Stop), "overlays" (the pointer and
    // keystroke switches), "capture" (microphone, system audio, frame rate,
    // format and quality), "privacy" (the privacy note), "saved" (the last
    // saved recording and Download copy) and "library" (the saved recordings,
    // on the Recordings tab). "status", "privacy" and "library" always stay.
    // Leave out "overlays", "capture" or "saved" to hide that block: the
    // capture choices stay in Settings and on the recording bar. The first five
    // stack on the Record tab in this order, under its title, and an error
    // always shows last. The tab that holds the first section comes first, and
    // a new panel opens on it.
    sections: &'static [&'static str],
    // false shows the recordings as cards (Tenko's), true as rows under a
    // header row.
    rows: bool,
    // Details, in order, each at most once: "size", "modified" (when it was
    // saved) and "type" (MP4, WEBM or GIF). Each needs a header (up to 36
    // characters, starting with a letter or digit). Rows show them as columns
    // in this order under these headers, with Tenko's own title in the
    // header's tooltip when it differs. Cards show the details listed, each in
    // the card's own place for it.
    details: &'static [(&'static str, &'static str)],
    // "day" (the day each was saved) or "format" (its file type) gathers the
    // recordings in folders. At most one. Leave it empty for one list. Every
    // recording stays in exactly one folder, and opening a folder never plays.
    groups: &'static [&'static str],
    // What opening a recording does: "play" (the player in the panel, Tenko's)
    // or "popout" (the shared video popup). Each tool the recording row lists
    // is also on the recording's menu (a right click on its card or row), so
    // with "popout" Play in the panel stays there. An animated GIF always opens
    // in the panel.
    open: &'static str,
}

// Tenko's own Screen Recorder: the Record tab first, cards with every detail,
// and a recording plays in the panel.
const RECENT: View = View {
    sections: &["status", "overlays", "capture", "privacy", "saved", "library"],
    rows: false,
    details: &[("size", "Size"), ("modified", "Modified"), ("type", "Type")],
    groups: &[],
    open: "play",
};

// Large recordings: one row each that leads with its size, then its type and
// when it was saved. The Record tab puts the capture choices and the last saved
// recording first and leaves out the overlay switches.
const INSPECT: View = View {
    sections: &["status", "capture", "saved", "privacy", "library"],
    rows: true,
    details: &[("size", "Size"), ("type", "Format"), ("modified", "Saved")],
    groups: &[],
    open: "play",
};

// Chronological: the Recordings tab first, one folder per day, each card with
// its size and type.
const STORY: View = View {
    sections: &["library", "status", "overlays", "capture", "privacy", "saved"],
    rows: false,
    details: &[("size", "Size"), ("type", "Type")],
    groups: &["day"],
    open: "play",
};

fn view(layout: &str) -> &'static View {
    match layout {
        "inspect" => &INSPECT,
        "story" => &STORY,
        _ => &RECENT,
    }
}

// True when a name appears twice.
fn repeated(names: &[&str]) -> bool {
    names.iter().enumerate().any(|(at, name)| names[..at].contains(name))
}

// Declare the panel after the shortcuts: the details, the Record tab's blocks
// and the library with its folders and recording row. No recording, name,
// path, size or count is sent.
fn declare(nodes: &mut String, view: &View) -> Result<(), String> {
    // A misspelt, repeated or missing name fails the render, so the panel never changes without notice.
    let sections = ["status", "overlays", "capture", "privacy", "saved", "library"];
    if view.sections.iter().any(|id| !sections.contains(id)) || repeated(view.sections)
        || ["status", "privacy", "library"].iter().any(|id| !view.sections.contains(id)) {
        return Err("Unknown, repeated or missing Screen Recorder section".into());
    }
    let fields: Vec<&str> = view.details.iter().map(|detail| detail.0).collect();
    if fields.iter().any(|field| !["size", "modified", "type"].contains(field)) || repeated(&fields) {
        return Err("Unknown or repeated recording detail".into());
    }
    if view.groups.len() > 1 || view.groups.iter().any(|key| !["day", "format"].contains(key)) {
        return Err("Unknown recording grouping, or more than one".into());
    }
    if !["play", "popout"].contains(&view.open) {
        return Err("Unknown way to open a recording".into());
    }
    node(nodes, "view", None, "column", if view.rows { "{\"token\":\"compact\"}" } else { "{}" });
    node(nodes, "columns", Some("view"), "row", "{}");
    for &(field, header) in view.details {
        node(nodes, &format!("columns.{field}"), Some("columns"), "text", &format!("{{\"text\":{}}}", quote(header)));
    }
    for &section in view.sections {
        if section != "library" {
            // A block Tenko draws with its own controls.
            node(nodes, section, Some("view"), "row", "{}");
            continue;
        }
        node(nodes, "library", Some("view"), "column", "{}");
        for &key in view.groups {
            node(nodes, &format!("library.by-{key}"), Some("library"), "row", "{}");
        }
        // The recording row stays the last child. Its first tool is what
        // opening a recording does, every tool it lists is on the recording's
        // menu in this order, and Play always stays.
        node(nodes, "library.row", Some("library"), "row", "{}");
        node(nodes, "library.row.tools", Some("library.row"), "row", "{}");
        let offered: &[&str] = if view.open == "popout" { &["popout", "play"] } else { &["play"] };
        for &tool in offered {
            let props = format!("{{\"action\":{},\"label\":{}}}", quote(tool), quote(tool));
            node(nodes, &format!("library.row.{tool}"), Some("library.row.tools"), "button", &props);
        }
    }
    Ok(())
}

// One public widget node, after the nodes before it.
fn node(nodes: &mut String, id: &str, parent: Option<&str>, kind: &str, props: &str) {
    let parent = parent.map_or_else(|| "null".to_string(), quote);
    nodes.push_str(&format!(",{{\"id\":{},\"parent\":{parent},\"kind\":\"{kind}\",\"props\":{props}}}", quote(id)));
}

// A JSON string.
fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            ch if u32::from(ch) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(ch))),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

// Tenko's render input and the shortcut reply are each one JSON object. Find
// where one member's value starts and ends: a number's digits, a string with
// its quotes, or a whole array or object.
fn member_at(json: &str, key: &str) -> Option<(usize, usize)> {
    let bytes = json.as_bytes();
    let mut at = space(bytes, 0);
    if bytes.get(at) != Some(&b'{') {
        return None;
    }
    at = space(bytes, at + 1);
    loop {
        if bytes.get(at) != Some(&b'"') {
            return None;
        }
        let name = skip(bytes, at)?;
        let colon = space(bytes, name);
        if bytes.get(colon) != Some(&b':') {
            return None;
        }
        let start = space(bytes, colon + 1);
        let end = skip(bytes, start)?;
        if json.get(at + 1..name - 1)? == key {
            return Some((start, end));
        }
        at = space(bytes, end);
        if bytes.get(at) != Some(&b',') {
            return None;
        }
        at = space(bytes, at + 1);
    }
}

fn member<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let (start, end) = member_at(json, key)?;
    json.get(start..end)
}

// A whole number member of Tenko's render input, such as a version.
fn number(json: &str, key: &str) -> Option<u64> {
    member(json, key)?.parse().ok()
}

// The end of the JSON value that starts at `at`.
fn skip(bytes: &[u8], at: usize) -> Option<usize> {
    match *bytes.get(at)? {
        b'"' => {
            let mut i = at + 1;
            loop {
                match *bytes.get(i)? {
                    b'\\' => i += 2,
                    b'"' => return Some(i + 1),
                    _ => i += 1,
                }
            }
        }
        b'{' | b'[' => {
            let mut depth = 0usize;
            let mut i = at;
            loop {
                match *bytes.get(i)? {
                    b'"' => {
                        i = skip(bytes, i)?;
                        continue;
                    }
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth = depth.checked_sub(1)?;
                        if depth == 0 {
                            return Some(i + 1);
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
        }
        _ => {
            let length = bytes[at..].iter().position(|b| matches!(b, b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r'));
            let end = length.map_or(bytes.len(), |length| at + length);
            (end > at).then_some(end)
        }
    }
}

fn space(bytes: &[u8], mut at: usize) -> usize {
    while matches!(bytes.get(at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
        at += 1;
    }
    at
}

struct Panel;

impl bindings::exports::nucleus::public_widget::widget::Guest for Panel {
    fn init(version: String) -> Result<(), String> {
        if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
    }

    fn render(_id: String, props: String) -> Result<String, String> {
        // The shortcuts exactly as earlier releases built them, for every
        // setting and every desktop. This also checks the input.
        let shortcuts = tenko_layout_sdk::render(&props, tools)?;
        // Older desktops get the original buttons.
        if number(&props, "panelToolbarVersion") != Some(1) {
            return Ok(shortcuts);
        }
        // A desktop that reads no view for this panel gets the shortcuts alone.
        if !number(&props, "panelViewVersion").is_some_and(|version| version >= 1) {
            return Ok(shortcuts);
        }
        let layout = member(&props, "settings")
            .and_then(|settings| member(settings, "layout"))
            .and_then(|raw| raw.strip_prefix('"')?.strip_suffix('"'))
            .unwrap_or_default();
        let mut nodes = String::new();
        declare(&mut nodes, view(layout))?;
        // The view follows the shortcut row, inside the same node list.
        let (_, end) = member_at(&shortcuts, "nodes").ok_or("Missing shortcuts")?;
        Ok(format!("{}{nodes}{}", &shortcuts[..end - 1], &shortcuts[end - 1..]))
    }

    fn on_event(_id: String, _event: String) -> Result<Option<String>, String> {
        Ok(None)
    }
}

bindings::export!(Panel with_types_in bindings);
