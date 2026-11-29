use anyhow::Result;
use serde_json::Value;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::sync::Semaphore;

fn extract_json_object_keys(text: &str, marker: &str, targets: &mut HashSet<String>) {
    if let Some(idx) = text.find(marker) {
        let rest = &text[idx + marker.len()..];
        if let Some(open_b) = rest.find('{') {
            let after_open = &rest[open_b..];
            let mut depth = 0usize;
            let mut end_pos = None;
            for (i, ch) in after_open.char_indices() {
                if ch == '{' {
                    depth += 1;
                } else if ch == '}' {
                    depth -= 1;
                    if depth == 0 {
                        end_pos = Some(i + 1);
                        break;
                    }
                }
            }
            if let Some(end_idx) = end_pos {
                let json_slice = &after_open[..end_idx];
                if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(json_slice) {
                    for k in map.keys() {
                        let clean = k.split('?').next().unwrap_or(k).trim_start_matches('/');
                        if !clean.is_empty() {
                            targets.insert(clean.to_string());
                        }
                    }
                }
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    if let Some(argument) = std::env::args().nth(1) {
        if argument == "--help" || argument == "-h" {
            println!("Usage: capture-assets\n\nHistorical asset capture from tutienpixel.online.\nRun from the repository root, or set GAME_BASE_DIR to a directory containing web/.\nRequires DATABASE_URL and network access; never run as part of a production build.");
            return Ok(());
        }
        anyhow::bail!("Unknown argument: {argument}. Use --help for usage.");
    }
    let base_dir = match std::env::var_os("GAME_BASE_DIR") {
        Some(path) => PathBuf::from(path),
        None => std::env::current_dir()?,
    };
    let web_dir = base_dir.join("web");
    if !web_dir.is_dir() {
        anyhow::bail!(
            "Missing web directory: {}. Run from the repository root or set GAME_BASE_DIR.",
            web_dir.display()
        );
    }

    // Validate required local configuration before making a network request.
    let database_url = std::env::var("DATABASE_URL")?;

    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/157.0.0.0 Safari/537.36")
        .timeout(std::time::Duration::from_secs(30))
        .build()?;

    let game_js_rel = "src/game.d72f502f81ee.js";
    let game_js_path = web_dir.join(game_js_rel);
    if !game_js_path.is_file() {
        println!("Downloading {}...", game_js_rel);
        let url = format!("https://tutienpixel.online/{}", game_js_rel);
        let resp = client.get(&url).send().await?;
        if resp.status().is_success() {
            let bytes = resp.bytes().await?;
            if let Some(p) = game_js_path.parent() {
                tokio::fs::create_dir_all(p).await?;
            }
            tokio::fs::write(&game_js_path, &bytes).await?;
            println!("Saved {} ({} bytes)", game_js_rel, bytes.len());
        } else {
            anyhow::bail!("Failed to download {}: HTTP {}", url, resp.status());
        }
    }

    let mut targets: HashSet<String> = HashSet::new();

    for item in [
        "manifest.webmanifest",
        "assets/website/logo-256.png",
        "landing-assets/tu-tien-2d-icon.webp",
        "landing-assets/og/tu-tien-2d-share.jpg",
        "assets/fonts/Galmuri11-vi.woff2",
        "assets/ui/hud-icons/icon-hud-event.png",
        "assets/ui/hud-icons/icon-hud-mail.png",
        "assets/ui/hud-icons/icon-hud-sect.png",
        "assets/ui/hud-icons/icon-hud-gear.png",
        "assets/ui/hud-icons/icon-hud-doi.png",
        "assets/ui/hud-icons/icon-hud-phi-hanh.png",
        "assets/ui/hud-icons/icon-hud-tu-dong.png",
        "assets/ui/hud-icons/icon-hud-toa.png",
        "landing-assets/dang-nhap/long-uyen.webp",
        "landing-assets/dang-nhap/lam-lang.webp",
        "landing-assets/dang-nhap/san-dau.webp",
        "landing-assets/dang-nhap/yen-lang.webp",
        "landing-assets/dang-nhap/chan-nui.webp",
        "landing-assets/dang-nhap/ma-dong.webp",
        "landing-assets/dang-nhap/phong-cho.webp",
        "landing-assets/dang-nhap/mo-linh-thach.webp",
        "landing-assets/dang-nhap/tam-lo.webp",
        "landing-assets/dang-nhap/chinh-dao.webp",
    ] {
        targets.insert(item.to_string());
    }

    if let Ok(js_text) = tokio::fs::read_to_string(&game_js_path).await {
        // 1. Extract all keys from ASSET_MANIFEST = { and ASSET_VERSIONS = {
        extract_json_object_keys(&js_text, "ASSET_MANIFEST = ", &mut targets);
        extract_json_object_keys(&js_text, "ASSET_VERSIONS = ", &mut targets);

        // 2. Also scan quoted asset strings
        for prefix in [
            "\"assets/",
            "'assets/",
            "\"landing-assets/",
            "'landing-assets/",
        ] {
            let quote = prefix.chars().next().unwrap();
            for (idx, _) in js_text.match_indices(prefix) {
                let start = idx + 1;
                let tail = &js_text[start..];
                if let Some(end_q) = tail.find(quote) {
                    if end_q < 240 {
                        let candidate = &tail[..end_q];
                        let clean = candidate.split('?').next().unwrap_or(candidate);
                        if (clean.ends_with(".png")
                            || clean.ends_with(".webp")
                            || clean.ends_with(".jpg")
                            || clean.ends_with(".jpeg")
                            || clean.ends_with(".gif")
                            || clean.ends_with(".svg")
                            || clean.ends_with(".woff2")
                            || clean.ends_with(".woff")
                            || clean.ends_with(".ttf")
                            || clean.ends_with(".mp3")
                            || clean.ends_with(".ogg")
                            || clean.ends_with(".wav")
                            || clean.ends_with(".mp4")
                            || clean.ends_with(".json"))
                            && !clean.contains('{')
                            && !clean.contains('*')
                            && !clean.contains('\\')
                        {
                            targets.insert(clean.to_string());
                        }
                    }
                }
            }
        }
    }

    let pool = sqlx::postgres::PgPoolOptions::new()
        .connect(&database_url)
        .await?;
    let val: Value = sqlx::query_scalar("SELECT document_value FROM pixel.runtime_documents WHERE document_key='network_and_assets'").fetch_one(&pool).await?;
    if let Some(paths) = val.get("PATHS").and_then(Value::as_object) {
        for pval in paths.values() {
            if let Some(s) = pval.as_str() {
                let clean = s.split('?').next().unwrap_or(s).trim_start_matches('/');
                if clean.starts_with("assets/") && clean.contains('.') {
                    targets.insert(clean.to_string());
                }
            }
        }
    }

    let styles_dir = web_dir.join("styles");
    if let Ok(mut entries) = tokio::fs::read_dir(&styles_dir).await {
        while let Ok(Some(entry)) = entries.next_entry().await {
            if let Ok(css_text) = tokio::fs::read_to_string(entry.path()).await {
                for part in css_text.split("url(").skip(1) {
                    if let Some(end_p) = part.find(')') {
                        let raw_u = part[..end_p].trim().trim_matches('"').trim_matches('\'');
                        if !raw_u.starts_with("data:") && !raw_u.starts_with("http") {
                            let clean = raw_u
                                .split('?')
                                .next()
                                .unwrap_or(raw_u)
                                .trim_start_matches("../")
                                .trim_start_matches('/');
                            if !clean.is_empty() && clean.contains('.') {
                                targets.insert(clean.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    let total_known = targets.len();
    let mut missing: Vec<String> = targets
        .into_iter()
        .filter(|rel| !web_dir.join(rel).is_file())
        .collect();
    missing.sort();

    let total = missing.len();
    println!(
        "Total known assets: {} | Missing to download: {}",
        total_known, total
    );

    let sem = Arc::new(Semaphore::new(48));
    let done_count = Arc::new(AtomicUsize::new(0));
    let ok_count = Arc::new(AtomicUsize::new(0));

    let mut handles = Vec::with_capacity(total);
    for rel_path in missing {
        let sem_clone = sem.clone();
        let client_clone = client.clone();
        let web_dir_clone = web_dir.clone();
        let done_clone = done_count.clone();
        let ok_clone = ok_count.clone();

        handles.push(tokio::spawn(async move {
            let _permit = sem_clone.acquire().await.unwrap();
            let dest = web_dir_clone.join(&rel_path);
            if !dest.is_file() {
                let url = format!("https://tutienpixel.online/{}", rel_path);
                if let Ok(resp) = client_clone.get(&url).send().await {
                    if resp.status().is_success() {
                        if let Ok(bytes) = resp.bytes().await {
                            if let Some(parent) = dest.parent() {
                                let _ = tokio::fs::create_dir_all(parent).await;
                            }
                            if tokio::fs::write(&dest, &bytes).await.is_ok() {
                                ok_clone.fetch_add(1, Ordering::Relaxed);
                            }
                        }
                    }
                }
            } else {
                ok_clone.fetch_add(1, Ordering::Relaxed);
            }
            let d = done_clone.fetch_add(1, Ordering::Relaxed) + 1;
            if d % 200 == 0 || d == total {
                println!(
                    "Progress: {}/{} ({} downloaded)",
                    d,
                    total,
                    ok_clone.load(Ordering::Relaxed)
                );
            }
        }));
    }

    for h in handles {
        let _ = h.await;
    }

    println!(
        "Completed asset sync! Downloaded {} / {} missing files to {}",
        ok_count.load(Ordering::Relaxed),
        total,
        web_dir.display()
    );
    if ok_count.load(Ordering::Relaxed) != total {
        anyhow::bail!(
            "Asset capture incomplete; inspect failed requests before using these files."
        );
    }
    Ok(())
}
