use crate::common::day_dir;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const COOLDOWN_MS: u128 = 3_000;

#[derive(Debug, Clone)]
pub struct Credentials {
    pub session: String,
    pub user_agent: String,
}

pub fn parse_env_text(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for raw_line in content.lines() {
        let mut line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("export ") {
            line = rest.trim_start();
        }
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let mut val = val.trim();
        if ((val.starts_with('"') && val.ends_with('"'))
            || (val.starts_with('\'') && val.ends_with('\'')))
            && val.len() >= 2
        {
            val = &val[1..val.len() - 1];
        }
        if !key.is_empty() {
            map.insert(key.to_string(), val.to_string());
        }
    }
    map
}

pub fn load_credentials(root: &Path) -> Result<Credentials, String> {
    let env_path = root.join(".env");
    let file_vars = if env_path.is_file() {
        let text = fs::read_to_string(&env_path)
            .map_err(|e| format!("Failed reading {}: {e}", env_path.display()))?;
        parse_env_text(&text)
    } else {
        HashMap::new()
    };

    let get_var = |name: &str| -> String {
        file_vars
            .get(name)
            .cloned()
            .or_else(|| env::var(name).ok())
            .unwrap_or_default()
            .trim()
            .to_string()
    };

    let session = get_var("AOC_SESSION");
    let user_agent = get_var("AOC_USER_AGENT");

    if session.is_empty() || session.contains("replace_with_your_aoc_session_cookie") {
        return Err(
            "AOC_SESSION is missing or still placeholder. Copy .env.example to .env and set your session cookie."
                .to_string(),
        );
    }
    if user_agent.is_empty()
        || user_agent.contains("your-username")
        || user_agent.contains("you@example.com")
    {
        return Err(
            "AOC_USER_AGENT is missing or still placeholder. Set a descriptive User-Agent (e.g., repo URL + email) in .env per AoC automation rules."
                .to_string(),
        );
    }

    Ok(Credentials {
        session,
        user_agent,
    })
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

fn enforce_cooldown(root: &Path) {
    let cache_dir = root.join(".aoc_cache");
    let _ = fs::create_dir_all(&cache_dir);
    let ts_path = cache_dir.join("last_request.ms");

    if let Ok(text) = fs::read_to_string(&ts_path)
        && let Ok(prev) = text.trim().parse::<u128>()
    {
        let elapsed = now_ms().saturating_sub(prev);
        if elapsed < COOLDOWN_MS {
            let wait = (COOLDOWN_MS - elapsed) as u64;
            thread::sleep(Duration::from_millis(wait));
        }
    }

    let _ = fs::write(&ts_path, now_ms().to_string());
}

fn run_curl(args: &[&str], creds: &Credentials) -> Result<(u16, String), String> {
    let cookie = format!("session={}", creds.session);
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.args(["-sS", "-w", "\n%{http_code}", "-A", &creds.user_agent, "-H"]);
    cmd.arg(format!("Cookie: {cookie}"));
    cmd.args(args);

    let output = cmd
        .output()
        .map_err(|e| format!("Failed to invoke /usr/bin/curl: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("curl failed: {}", stderr.trim()));
    }

    let raw = String::from_utf8_lossy(&output.stdout).into_owned();
    let Some((body, code_str)) = raw.rsplit_once('\n') else {
        return Err(format!("Unexpected curl response format: {raw}"));
    };
    let status: u16 = code_str
        .trim()
        .parse()
        .map_err(|_| format!("Invalid HTTP status code from curl: {code_str}"))?;
    Ok((status, body.to_string()))
}

pub enum FetchOutcome {
    Cached,
    Downloaded,
}

fn fetch_aoc_get(root: &Path, url: &str, year: u16, day: u8) -> Result<String, String> {
    let creds = load_credentials(root)?;
    enforce_cooldown(root);

    let (status, body) = run_curl(&[url], &creds)?;
    if status == 404 {
        return Err(format!(
            "HTTP 404 for {year} day {day} — puzzle is not unlocked yet or URL is invalid."
        ));
    }
    if status != 200 {
        return Err(format!(
            "Failed to download from {url} (HTTP {status}): {}",
            body.trim()
        ));
    }
    Ok(body)
}

pub fn fetch_input(
    root: &Path,
    year: u16,
    day: u8,
    force: bool,
) -> Result<FetchOutcome, String> {
    let dir = day_dir(root, year, day);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed creating {}: {e}", dir.display()))?;
    let input_path = dir.join("input.txt");

    if !force && input_path.is_file() {
        let meta = fs::metadata(&input_path).map_err(|e| e.to_string())?;
        if meta.len() > 0 {
            return Ok(FetchOutcome::Cached);
        }
    }

    let url = format!("https://adventofcode.com/{year}/day/{day}/input");
    let body = fetch_aoc_get(root, &url, year, day)?;

    let trimmed = body.trim_start();
    if trimmed.starts_with("<!DOCTYPE") || trimmed.starts_with("<html") {
        return Err(
            "Received HTML instead of puzzle input (your AOC_SESSION cookie may be expired)."
                .to_string(),
        );
    }

    fs::write(&input_path, body)
        .map_err(|e| format!("Failed writing {}: {e}", input_path.display()))?;
    Ok(FetchOutcome::Downloaded)
}

pub fn fetch_question(
    root: &Path,
    year: u16,
    day: u8,
    force: bool,
) -> Result<FetchOutcome, String> {
    let dir = day_dir(root, year, day);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed creating {}: {e}", dir.display()))?;
    let question_path = dir.join("question.md");

    if !force && question_path.is_file() {
        let meta = fs::metadata(&question_path).map_err(|e| e.to_string())?;
        if meta.len() > 0 {
            return Ok(FetchOutcome::Cached);
        }
    }

    let url = format!("https://adventofcode.com/{year}/day/{day}");
    let html = fetch_aoc_get(root, &url, year, day)?;

    let Some(markdown) = extract_question_markdown(&html) else {
        return Err(format!(
            "Could not locate puzzle description on {url} (puzzle may not be unlocked yet)."
        ));
    };

    fs::write(&question_path, format!("{markdown}\n"))
        .map_err(|e| format!("Failed writing {}: {e}", question_path.display()))?;
    Ok(FetchOutcome::Downloaded)
}

fn decode_html_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp..];
        if let Some(semi) = after.find(';')
            && semi <= 12
        {
            let entity = &after[1..semi];
            let replacement = match entity {
                "apos" | "#39" => Some('\''),
                "quot" => Some('"'),
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "nbsp" => Some(' '),
                "mdash" => Some('—'),
                "ndash" => Some('–'),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    u32::from_str_radix(&entity[2..], 16)
                        .ok()
                        .and_then(char::from_u32)
                }
                _ if entity.starts_with('#') => entity[1..]
                    .parse::<u32>()
                    .ok()
                    .and_then(char::from_u32),
                _ => None,
            };
            if let Some(ch) = replacement {
                out.push(ch);
                rest = &after[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &after[1..];
    }
    out.push_str(rest);
    out
}

fn extract_attr(tag_inner: &str, attr_name: &str) -> Option<String> {
    let lower = tag_inner.to_ascii_lowercase();
    let needle = format!("{attr_name}=");
    let pos = lower.find(&needle)?;
    let after = tag_inner[pos + needle.len()..].trim_start();
    let quote = after.chars().next()?;
    if quote == '"' || quote == '\'' {
        let rest = &after[1..];
        let end = rest.find(quote)?;
        Some(rest[..end].to_string())
    } else {
        let end = after.find(char::is_whitespace).unwrap_or(after.len());
        Some(after[..end].to_string())
    }
}

fn push_blank_line(buf: &mut String) {
    while buf.ends_with(' ') {
        buf.pop();
    }
    if buf.is_empty() {
        return;
    }
    if !buf.ends_with('\n') {
        buf.push_str("\n\n");
    } else if !buf.ends_with("\n\n") {
        buf.push('\n');
    }
}

fn push_newline(buf: &mut String) {
    while buf.ends_with(' ') {
        buf.pop();
    }
    if !buf.is_empty() && !buf.ends_with('\n') {
        buf.push('\n');
    }
}

fn push_collapsed_prose(buf: &mut String, decoded: &str) {
    let mut prev_space = buf.is_empty() || buf.ends_with('\n') || buf.ends_with(' ');
    for ch in decoded.chars() {
        if ch.is_ascii_whitespace() {
            if !prev_space {
                buf.push(' ');
                prev_space = true;
            }
        } else {
            buf.push(ch);
            prev_space = false;
        }
    }
}

fn article_html_to_markdown(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_pre = false;
    let mut in_code = false;
    let mut link_href: Option<String> = None;
    let mut link_text = String::new();

    let mut i = 0;
    while i < html.len() {
        if html[i..].starts_with('<')
            && let Some(rel_end) = html[i..].find('>')
        {
            let raw_tag = html[i + 1..i + rel_end].trim();
            let is_closing = raw_tag.starts_with('/');
            let name = raw_tag
                .trim_start_matches('/')
                .split(|c: char| c.is_ascii_whitespace() || c == '/')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();

            match name.as_str() {
                "h2" => {
                    if is_closing {
                        push_blank_line(&mut out);
                    } else {
                        push_blank_line(&mut out);
                        out.push_str("## ");
                    }
                }
                "p" => push_blank_line(&mut out),
                "pre" => {
                    if is_closing {
                        in_pre = false;
                        if !out.ends_with('\n') {
                            out.push('\n');
                        }
                        out.push_str("```\n\n");
                    } else {
                        push_blank_line(&mut out);
                        out.push_str("```\n");
                        in_pre = true;
                    }
                }
                "code" if !in_pre => {
                    in_code = !is_closing;
                    let target = if link_href.is_some() {
                        &mut link_text
                    } else {
                        &mut out
                    };
                    target.push('`');
                }
                "em" if !in_pre && !in_code => {
                    let target = if link_href.is_some() {
                        &mut link_text
                    } else {
                        &mut out
                    };
                    target.push_str("**");
                }
                "ul" => {
                    if is_closing {
                        push_blank_line(&mut out);
                    } else {
                        push_blank_line(&mut out);
                    }
                }
                "li" => {
                    if is_closing {
                        push_newline(&mut out);
                    } else {
                        push_newline(&mut out);
                        out.push_str("- ");
                    }
                }
                "br" => {
                    if in_pre {
                        out.push('\n');
                    } else {
                        push_newline(&mut out);
                    }
                }
                "a" => {
                    if is_closing {
                        if let Some(href) = link_href.take() {
                            let label = link_text.trim();
                            out.push_str(&format!("[{label}]({href})"));
                            link_text.clear();
                        }
                    } else if let Some(mut href) = extract_attr(raw_tag, "href") {
                        if href.starts_with('/') {
                            href = format!("https://adventofcode.com{href}");
                        }
                        link_href = Some(href);
                        link_text.clear();
                    }
                }
                _ => {}
            }

            i += rel_end + 1;
            continue;
        }

        let step = html[i..].chars().next().map_or(1, char::len_utf8);
        let next_lt = html[i + step..].find('<').map_or(html.len(), |p| i + step + p);
        let decoded = decode_html_entities(&html[i..next_lt]);
        if in_pre {
            out.push_str(&decoded);
        } else if link_href.is_some() {
            push_collapsed_prose(&mut link_text, &decoded);
        } else {
            push_collapsed_prose(&mut out, &decoded);
        }
        i = next_lt;
    }

    out.trim().to_string()
}

pub fn extract_question_markdown(html: &str) -> Option<String> {
    let mut parts = Vec::new();
    let mut pos = 0;

    while let Some(rel_start) = html[pos..].find("<article") {
        let tag_start = pos + rel_start;
        let after_kw = &html[tag_start + "<article".len()..];
        let Some(first_ch) = after_kw.chars().next() else {
            break;
        };
        if !first_ch.is_ascii_whitespace() && first_ch != '>' {
            pos = tag_start + "<article".len();
            continue;
        }
        let Some(tag_end_rel) = html[tag_start..].find('>') else {
            break;
        };
        let open_tag = &html[tag_start..tag_start + tag_end_rel + 1];
        let body_start = tag_start + tag_end_rel + 1;
        let Some(close_rel) = html[body_start..].find("</article>") else {
            break;
        };
        let inner = &html[body_start..body_start + close_rel];
        pos = body_start + close_rel + "</article>".len();

        if open_tag.contains("day-desc") {
            let md = article_html_to_markdown(inner);
            if !md.is_empty() {
                parts.push(md);
            }
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join("\n\n---\n\n"))
    }
}

pub fn extract_article_text(html: &str) -> String {
    let slice = if let Some(start) = html.find("<article>")
        && let Some(end_rel) = html[start..].find("</article>")
    {
        &html[start + "<article>".len()..start + end_rel]
    } else {
        html
    };

    let mut stripped = String::with_capacity(slice.len());
    let mut in_tag = false;
    for ch in slice.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                stripped.push(' ');
            }
            _ if !in_tag => stripped.push(ch),
            _ => {}
        }
    }

    decode_html_entities(&stripped)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmitOutcome {
    Correct,
    AlreadySolved,
    Cooldown,
    Wrong,
    Other,
}

pub fn submit_answer(
    root: &Path,
    year: u16,
    day: u8,
    part: u8,
    answer: &str,
) -> Result<SubmitOutcome, String> {
    let creds = load_credentials(root)?;
    enforce_cooldown(root);

    let url = format!("https://adventofcode.com/{year}/day/{day}/answer");
    let level_arg = format!("level={part}");
    let answer_arg = format!("answer={}", answer.trim());

    let (status, body) = run_curl(
        &[
            "-X",
            "POST",
            "--data-urlencode",
            &level_arg,
            "--data-urlencode",
            &answer_arg,
            &url,
        ],
        &creds,
    )?;

    if status != 200 {
        return Err(format!("HTTP {status} when submitting answer."));
    }

    let msg = extract_article_text(&body);
    let (outcome, label) = if msg.contains("That's the right answer") {
        (SubmitOutcome::Correct, "[CORRECT]")
    } else if msg.contains("already complete") || msg.contains("Did you already complete it") {
        (SubmitOutcome::AlreadySolved, "[ALREADY SOLVED]")
    } else if msg.contains("gave an answer too recently") {
        (SubmitOutcome::Cooldown, "[COOLDOWN]")
    } else if msg.contains("not the right answer") {
        (SubmitOutcome::Wrong, "[WRONG]")
    } else {
        (SubmitOutcome::Other, "[RESPONSE]")
    };

    println!("{label} {msg}");
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dotenv_lines() {
        let env = parse_env_text(
            "# comment\nexport AOC_SESSION=\"abc123\"\nAOC_USER_AGENT='github.com/u/r by a@b.c'\n",
        );
        assert_eq!(env.get("AOC_SESSION").map(String::as_str), Some("abc123"));
        assert_eq!(
            env.get("AOC_USER_AGENT").map(String::as_str),
            Some("github.com/u/r by a@b.c")
        );
    }

    #[test]
    fn extracts_and_cleans_article_html() {
        let html = "<html><body><main><article><p>That&apos;s the <em>right</em> answer! You got <span class=\"day-success\">one gold star</span>.</p></article></main></body></html>";
        assert_eq!(
            extract_article_text(html),
            "That's the right answer! You got one gold star ."
        );
    }

    #[test]
    fn converts_day_desc_articles_to_markdown() {
        let html = r#"
        <html><body><main>
        <article class="day-desc">
          <h2>--- Day 1: Secret ---</h2>
          <p>Check <code>a &lt; b</code> and <em>important</em> <span title="egg">values</span>: <a href="/2026/about">about</a>.</p>
          <pre><code>L68
<em>0</em> &amp; 1
</code></pre>
          <ul><li>First item</li><li>Second <code>x</code></li></ul>
        </article>
        <article class="day-desc">
          <h2 id="part2">--- Part Two ---</h2>
          <p>It&apos;s <code><em>42</em></code>.</p>
        </article>
        <article><p>Ignore non day-desc article.</p></article>
        </main></body></html>
        "#;

        let md = extract_question_markdown(html).expect("should parse markdown");
        assert!(md.contains("## --- Day 1: Secret ---"));
        assert!(md.contains("Check `a < b` and **important** values: [about](https://adventofcode.com/2026/about)."));
        assert!(md.contains("```\nL68\n0 & 1\n```"));
        assert!(md.contains("- First item\n- Second `x`"));
        assert!(md.contains("---\n\n## --- Part Two ---"));
        assert!(md.contains("It's `42`."));
        assert!(!md.contains("Ignore non day-desc"));
    }
}
