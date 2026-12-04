use crate::common::{html_to_markdown, write_source, SourceEntry};
use html_escape::decode_html_entities;
use regex::Regex;
use reqwest::blocking::{Client, Response};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::thread;
use std::time::Duration;

const USER_AGENT: &str = "FTUSA-Source-Bank/1.0";

pub struct AuthorConfig {
    pub author: &'static str,
    pub wordpress_site: Option<&'static str>,
    pub substack_base: Option<&'static str>,
}

pub const AUTHORS: &[AuthorConfig] = &[
    AuthorConfig {
        author: "jehu",
        wordpress_site: Some("therealmovement.wordpress.com"),
        substack_base: Some("https://damnjehu.substack.com"),
    },
    AuthorConfig {
        author: "zer0h0urs",
        wordpress_site: Some("zer0h0urs.wordpress.com"),
        substack_base: Some("https://h0rr0rl0gical.substack.com"),
    },
];

pub fn find_author(name: &str) -> Option<&'static AuthorConfig> {
    AUTHORS.iter().find(|a| a.author == name)
}

fn get_with_retry(client: &Client, url: &str) -> Result<Response, String> {
    let mut delay = 5u64;
    for attempt in 0..6 {
        let resp = client
            .get(url)
            .send()
            .map_err(|e| format!("GET {url} failed: {e}"))?;
        if resp.status().as_u16() != 429 || attempt == 5 {
            return Ok(resp);
        }
        let wait = resp
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(delay);
        println!("  Rate limited, waiting {wait}s: {url}");
        thread::sleep(Duration::from_secs(wait));
        delay *= 2;
    }
    Err(format!("GET {url} exceeded retry attempts"))
}

fn fetch_wordpress(
    client: &Client,
    cfg: &AuthorConfig,
    site: &str,
    out_dir: &Path,
    overwrite: bool,
) -> Result<(usize, usize), String> {
    let mut saved = 0usize;
    let mut skipped = 0usize;
    let mut page_handle: Option<String> = None;

    loop {
        let mut url = format!("https://public-api.wordpress.com/rest/v1.1/sites/{site}/posts/?number=100");
        if let Some(ref handle) = page_handle {
            url.push_str("&page_handle=");
            url.push_str(&url_encode_component(handle));
        }

        let resp = get_with_retry(client, &url)?;
        if !resp.status().is_success() {
            return Err(format!("WordPress API error {} for {url}", resp.status()));
        }
        let data: Value = resp
            .json()
            .map_err(|e| format!("WordPress JSON parse error: {e}"))?;
        let posts = data
            .get("posts")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        if posts.is_empty() {
            break;
        }

        for post in posts {
            let raw_title = post
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("Untitled");
            let title = decode_html_entities(raw_title).trim().to_string();
            let date = post.get("date").and_then(|v| v.as_str()).unwrap_or("");
            let post_url = post.get("URL").and_then(|v| v.as_str()).unwrap_or("");
            let slug = post.get("slug").and_then(|v| v.as_str()).unwrap_or(&title);
            let content = post.get("content").and_then(|v| v.as_str()).unwrap_or("");

            let mut tag_set = BTreeSet::new();
            for field in ["tags", "categories"] {
                if let Some(obj) = post.get(field).and_then(|v| v.as_object()) {
                    for k in obj.keys() {
                        if !k.eq_ignore_ascii_case("uncategorized") {
                            tag_set.insert(k.clone());
                        }
                    }
                }
            }
            let tags: Vec<String> = tag_set.into_iter().collect();
            let body_md = html_to_markdown(content);
            let entry = SourceEntry {
                title: &title,
                author: cfg.author,
                type_: "post",
                platform: "wordpress",
                date,
                url: post_url,
                body_md: &body_md,
                slug,
                topics: &[],
                tags: &tags,
                status: "exact",
            };
            if write_source(out_dir, &entry, overwrite)?.is_some() {
                saved += 1;
            } else {
                skipped += 1;
            }
        }

        page_handle = data
            .get("meta")
            .and_then(|m| m.get("next_page"))
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(String::from);
        if page_handle.is_none() {
            break;
        }
        thread::sleep(Duration::from_millis(300));
    }

    Ok((saved, skipped))
}

fn url_encode_component(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn collect_substack_slugs(client: &Client, base: &str) -> Result<Vec<String>, String> {
    let mut slugs = Vec::new();
    let mut seen = BTreeSet::new();

    // Try sitemap.xml first; if 404, fall back to /api/v1/archive pagination.
    let sitemap_url = format!("{base}/sitemap.xml");
    let sitemap_resp = get_with_retry(client, &sitemap_url)?;
    if sitemap_resp.status().is_success() {
        let text = sitemap_resp.text().map_err(|e| e.to_string())?;
        let re = Regex::new(r"<loc>[^<]*/p/([^</?]+)</loc>").unwrap();
        for caps in re.captures_iter(&text) {
            let slug = caps[1].trim().to_string();
            if seen.insert(slug.clone()) {
                slugs.push(slug);
            }
        }
        if !slugs.is_empty() {
            return Ok(slugs);
        }
    }

    let mut offset = 0usize;
    let limit = 12usize;
    loop {
        let url = if offset == 0 {
            format!("{base}/api/v1/archive?sort=new&limit={limit}")
        } else {
            format!("{base}/api/v1/archive?sort=new&limit={limit}&offset={offset}")
        };
        let resp = get_with_retry(client, &url)?;
        if !resp.status().is_success() {
            return Err(format!("Substack archive error {} for {url}", resp.status()));
        }
        let payload: Value = resp.json().map_err(|e| e.to_string())?;
        let items = if let Some(arr) = payload.as_array() {
            arr.clone()
        } else {
            payload
                .get("posts")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default()
        };
        if items.is_empty() {
            break;
        }
        for item in &items {
            if let Some(slug) = item.get("slug").and_then(|v| v.as_str()) {
                if !slug.is_empty() && seen.insert(slug.to_string()) {
                    slugs.push(slug.to_string());
                }
            }
        }
        if items.len() < limit {
            break;
        }
        offset += limit;
        thread::sleep(Duration::from_millis(500));
    }

    Ok(slugs)
}

fn fetch_substack(
    client: &Client,
    cfg: &AuthorConfig,
    base: &str,
    out_dir: &Path,
    overwrite: bool,
) -> Result<(usize, usize, Vec<String>), String> {
    let mut saved = 0usize;
    let mut skipped = 0usize;
    let mut failed = Vec::new();

    let slugs = collect_substack_slugs(client, base)?;
    let existing: Vec<String> = fs::read_dir(out_dir)
        .ok()
        .map(|rd| {
            rd.filter_map(Result::ok)
                .filter_map(|e| e.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default();

    for slug in slugs {
        let suffix = format!("-{slug}.md");
        if !overwrite && existing.iter().any(|name| name.ends_with(&suffix)) {
            skipped += 1;
            continue;
        }
        let post_api = format!("{base}/api/v1/posts/{slug}");
        let resp = get_with_retry(client, &post_api)?;
        if !resp.status().is_success() {
            failed.push(format!("{slug} (HTTP {})", resp.status().as_u16()));
            continue;
        }
        let detail: Value = resp.json().map_err(|e| e.to_string())?;
        let audience_flag = detail
            .get("audience")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let body_html = detail
            .get("body_html")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if audience_flag == "only_paid" || body_html.is_empty() {
            failed.push(format!("{slug} (paywalled or empty)"));
            continue;
        }

        let raw_title = detail
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Untitled");
        let title = decode_html_entities(raw_title).trim().to_string();
        let date = detail
            .get("post_date")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let canonical = detail
            .get("canonical_url")
            .and_then(|v| v.as_str())
            .map(String::from)
            .unwrap_or_else(|| format!("{base}/p/{slug}"));
        let tags: Vec<String> = detail
            .get("postTags")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|t| t.get("name").and_then(|n| n.as_str()).map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let body_md = html_to_markdown(body_html);

        let entry = SourceEntry {
            title: &title,
            author: cfg.author,
            type_: "post",
            platform: "substack",
            date,
            url: &canonical,
            body_md: &body_md,
            slug: &slug,
            topics: &[],
            tags: &tags,
            status: "exact",
        };
        if write_source(out_dir, &entry, overwrite)?.is_some() {
            saved += 1;
        } else {
            skipped += 1;
        }
        thread::sleep(Duration::from_secs(1));
    }

    Ok((saved, skipped, failed))
}

pub fn run_ingest(
    root: &Path,
    author_name: &str,
    only: &str,
    overwrite: bool,
) -> Result<(), String> {
    let cfg = find_author(author_name).ok_or_else(|| {
        let known = AUTHORS
            .iter()
            .map(|a| a.author)
            .collect::<Vec<_>>()
            .join(", ");
        format!("Unknown author '{author_name}'. Known authors: {known}")
    })?;

    let client = Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let out_dir = root.join("sources").join(cfg.author).join("posts");

    if matches!(only, "all" | "wordpress") {
        if let Some(site) = cfg.wordpress_site {
            let (saved, skipped) = fetch_wordpress(&client, cfg, site, &out_dir, overwrite)?;
            println!("WordPress ({}): saved {saved}, already present {skipped}", cfg.author);
        }
    }

    if matches!(only, "all" | "substack") {
        if let Some(base) = cfg.substack_base {
            let (saved, skipped, failed) = fetch_substack(&client, cfg, base, &out_dir, overwrite)?;
            println!(
                "Substack ({}): saved {saved}, already present {skipped}, failed {}",
                cfg.author,
                failed.len()
            );
            for item in failed {
                println!("  Failed: {item}");
            }
        }
    }

    println!("Run `ft-bank index` to update the catalogs.");
    Ok(())
}
