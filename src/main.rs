#![forbid(unsafe_code)]
//! SigmaOS-video-cut — video cutting CLI.
//!
//! Project (state at --file PATH or $XDG_DATA_HOME/sigmaos/project.json):
//!   new <name> | clip add <id> "<name>" <start> <end>
//!   clip remove <id> | clips | timeline | export <out.json>
//!
//! Codecs (state at --codecs PATH or $XDG_DATA_HOME/sigmaos/codecs.json):
//!   codec add <name> --type video|audio|image --ext mp4,mkv...
//!   codec find <ext> | codec list | codec remove <name>
//!
//!   probe <file>    media metadata via ffprobe (if installed)

use sigmaos_video_cut::codec::{Codec, CodecRegistry, CodecType};
use sigmaos_video_cut::{VideoClip, VideoCutProject};
use std::path::PathBuf;
use std::process::ExitCode;

fn xdg(file: &str) -> PathBuf {
    std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share")
        })
        .join("sigmaos")
        .join(file)
}

fn load_project(path: &PathBuf) -> VideoCutProject {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|_| VideoCutProject::load_from(path).ok())
        .unwrap_or_else(|| VideoCutProject::new("untitled"))
}

fn load_codecs(path: &PathBuf) -> CodecRegistry {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|_| CodecRegistry::load_from(path).ok())
        .unwrap_or_default()
}

fn parse_t(s: &str) -> Option<u64> {
    // accept seconds or HH:MM:SS[.f]
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() == 3 {
        let h: u64 = parts[0].parse().ok()?;
        let m: u64 = parts[1].parse().ok()?;
        let sec: f64 = parts[2].parse().ok()?;
        return Some(h * 3600 + m * 60 + sec as u64);
    }
    if parts.len() == 2 {
        let m: u64 = parts[0].parse().ok()?;
        let sec: f64 = parts[1].parse().ok()?;
        return Some(m * 60 + sec as u64);
    }
    s.parse::<f64>().ok().map(|f| f as u64)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: video-cut [--file P] [--codecs P] new|clip|clips|timeline|export|codec|probe ...");
        return ExitCode::from(2);
    }
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    let mut pfile = xdg("project.json");
    let mut cfile = xdg("codecs.json");
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--file" => {
                if let Some(v) = args.get(i + 1) {
                    pfile = PathBuf::from(v);
                }
                i += 2;
            }
            "--codecs" => {
                if let Some(v) = args.get(i + 1) {
                    cfile = PathBuf::from(v);
                }
                i += 2;
            }
            _ => {
                rest.push(args[i].clone());
                i += 1;
            }
        }
    }
    let persist_p = |p: &VideoCutProject| -> Result<(), String> {
        if let Some(d) = pfile.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        p.save_to(&pfile).map_err(|e| e.to_string())
    };
    let persist_c = |c: &CodecRegistry| -> Result<(), String> {
        if let Some(d) = cfile.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        c.save_to(&cfile)
    };
    let cmd = rest[0].as_str();
    let code = match cmd {
        "new" => {
            let name = rest.get(1).cloned().unwrap_or_else(|| "untitled".into());
            let p = VideoCutProject::new(name);
            match persist_p(&p) {
                Ok(()) => {
                    println!("created project '{}'", p.name);
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "clip" => {
            let mut p = load_project(&pfile);
            match rest.get(1).map(String::as_str) {
                Some("add") => {
                    let (Some(id), Some(name), Some(s), Some(e_)) = (
                        rest.get(2),
                        rest.get(3),
                        rest.get(4).and_then(|v| parse_t(v)),
                        rest.get(5).and_then(|v| parse_t(v)),
                    ) else {
                        return ExitCode::from(2);
                    };
                    let clip = VideoClip {
                        id: id.clone(),
                        name: name.clone(),
                        start_seconds: s,
                        end_seconds: e_,
                    };
                    match p.add_clip(clip) {
                        Ok(()) => match persist_p(&p) {
                            Ok(()) => {
                                println!("added clip {id}");
                                ExitCode::SUCCESS
                            }
                            Err(e) => fail(e),
                        },
                        Err(e) => fail(e.to_string()),
                    }
                }
                Some("remove") => {
                    let Some(id) = rest.get(2) else {
                        return ExitCode::from(2);
                    };
                    match p.remove_clip(id) {
                        Some(_) => match persist_p(&p) {
                            Ok(()) => {
                                println!("removed {id}");
                                ExitCode::SUCCESS
                            }
                            Err(e) => fail(e),
                        },
                        None => fail(format!("clip '{id}' not found")),
                    }
                }
                _ => ExitCode::from(2),
            }
        }
        "clips" => {
            let p = load_project(&pfile);
            for c in p.clips() {
                println!(
                    "{:<12} {:<24} {} -> {}",
                    c.id, c.name, c.start_seconds, c.end_seconds
                );
            }
            println!("-- {} clip(s) in '{}'", p.clip_count(), p.name);
            ExitCode::SUCCESS
        }
        "timeline" => {
            let p = load_project(&pfile);
            for (name, s, e) in p.export_timeline() {
                println!("{name}\t{s}\t{e}\t{}s", e - s);
            }
            ExitCode::SUCCESS
        }
        "export" => {
            let p = load_project(&pfile);
            match p.save_to(rest.get(1).map(String::as_str).unwrap_or("project.json")) {
                Ok(()) => {
                    println!("exported");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e.to_string()),
            }
        }
        "codec" => {
            let mut reg = load_codecs(&cfile);
            match rest.get(1).map(String::as_str) {
                Some("add") => {
                    let (Some(name), Some(ty), Some(exts)) = (
                        rest.get(2),
                        rest.iter()
                            .position(|s| s == "--type")
                            .and_then(|i| rest.get(i + 1)),
                        rest.iter()
                            .position(|s| s == "--ext")
                            .and_then(|i| rest.get(i + 1)),
                    ) else {
                        return ExitCode::from(2);
                    };
                    let t = match ty.as_str() {
                        "video" => CodecType::Video,
                        "audio" => CodecType::Audio,
                        "image" => CodecType::Image,
                        _ => return fail(format!("bad type '{ty}'")),
                    };
                    let mut codec = Codec::new(name.clone(), t);
                    for e in exts.split(',') {
                        let e = e.trim().trim_start_matches('.');
                        if !e.is_empty() {
                            codec.add_extension(e.to_string());
                        }
                    }
                    reg.register(codec);
                    match persist_c(&reg) {
                        Ok(()) => {
                            println!("registered codec {name}");
                            ExitCode::SUCCESS
                        }
                        Err(e) => fail(e),
                    }
                }
                Some("find") => {
                    let Some(ext) = rest.get(2) else {
                        return ExitCode::from(2);
                    };
                    match reg.find_by_extension(ext.trim_start_matches('.')) {
                        Some(c) => {
                            println!("{} ({:?}) exts={:?}", c.name, c.codec_type, c.extensions);
                            ExitCode::SUCCESS
                        }
                        None => fail(format!("no codec for '.{ext}'")),
                    }
                }
                Some("list") => {
                    let mut v: Vec<_> = reg.codecs().collect();
                    v.sort_by(|a, b| a.name.cmp(&b.name));
                    for c in v {
                        println!(
                            "{:<16} {:<6} {}",
                            c.name,
                            format!("{:?}", c.codec_type),
                            c.extensions.join(",")
                        );
                    }
                    ExitCode::SUCCESS
                }
                Some("remove") => {
                    // rebuild without codec
                    let name = rest.get(2).cloned().unwrap_or_default();
                    let mut nr = CodecRegistry::new();
                    let mut found = false;
                    for c in reg.codecs() {
                        if c.name == name {
                            found = true;
                            continue;
                        }
                        nr.register(c.clone());
                    }
                    if !found {
                        return fail(format!("codec '{name}' not found"));
                    }
                    reg = nr;
                    match persist_c(&reg) {
                        Ok(()) => {
                            println!("removed {name}");
                            ExitCode::SUCCESS
                        }
                        Err(e) => fail(e),
                    }
                }
                _ => ExitCode::from(2),
            }
        }
        "probe" => {
            let Some(f) = rest.get(1) else {
                return ExitCode::from(2);
            };
            match std::process::Command::new("ffprobe")
                .args([
                    "-v",
                    "quiet",
                    "-print_format",
                    "json",
                    "-show_format",
                    "-show_streams",
                    f,
                ])
                .output()
            {
                Ok(out) if out.status.success() => {
                    let text = String::from_utf8_lossy(&out.stdout);
                    // extract a few fields without a JSON dep
                    for line in text.lines() {
                        let t = line.trim();
                        if t.contains("\"codec_name\"")
                            || t.contains("\"width\"")
                            || t.contains("\"height\"")
                            || t.contains("\"duration\"")
                            || t.contains("\"format_name\"")
                            || t.contains("\"bit_rate\"")
                        {
                            println!("{t}");
                        }
                    }
                    ExitCode::SUCCESS
                }
                _ => fail(format!(
                    "ffprobe failed for {f} (install ffmpeg or check file)"
                )),
            }
        }
        _ => {
            eprintln!("unknown command: {cmd}");
            ExitCode::from(2)
        }
    };
    code
}
