use regex::Regex;
use scraper::{ElementRef, Html, Node};
use std::fs;
use std::path::{Path, PathBuf};

/// Locate the ft-source-bank repository root by walking upward from the current directory
/// or from the executable location until `sources/` and `topics/` are found.
pub fn find_repo_root() -> Result<PathBuf, String> {
    if let Ok(cwd) = std::env::current_dir() {
        for ancestor in cwd.ancestors() {
            if ancestor.join("sources").is_dir() && ancestor.join("topics").is_dir() {
                return Ok(ancestor.to_path_buf());
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors() {
            if ancestor.join("sources").is_dir() && ancestor.join("topics").is_dir() {
                return Ok(ancestor.to_path_buf());
            }
        }
    }
    Err("Could not locate ft-source-bank root (expected sources/ and topics/ directories).".into())
}

pub fn slugify(text: &str, fallback: &str) -> String {
    let re = Regex::new(r"[^a-z0-9]+").unwrap();
    let lower = text.to_lowercase();
    let cleaned = re.replace_all(&lower, "-");
    let trimmed = cleaned.trim_matches('-');
    let truncated: String = trimmed.chars().take(80).collect();
    let final_slug = truncated.trim_end_matches('-');
    if final_slug.is_empty() {
        fallback.to_string()
    } else {
        final_slug.to_string()
    }
}

pub fn html_to_markdown(html_text: &str) -> String {
    let doc = Html::parse_fragment(html_text);
    let mut out = String::new();
    let mut ctx = RenderCtx::default();

    for child in doc.root_element().children() {
        render_node(child, &mut out, &mut ctx);
    }

    cleanup_markdown(&out)
}

#[derive(Default)]
struct RenderCtx {
    in_blockquote: bool,
    in_pre: bool,
    in_link: bool,
    list_stack: Vec<(bool, usize)>, // (is_ordered, count)
}

fn render_node(node: ego_tree::NodeRef<Node>, out: &mut String, ctx: &mut RenderCtx) {
    match node.value() {
        Node::Text(text) => {
            if ctx.in_pre {
                out.push_str(&text.text);
            } else {
                let re = Regex::new(r"[ \t\r\n]+").unwrap();
                let collapsed = re.replace_all(&text.text, " ");
                out.push_str(&collapsed);
            }
        }
        Node::Element(el) => {
            let tag = el.name().to_ascii_lowercase();
            if matches!(tag.as_str(), "script" | "style" | "noscript" | "svg") {
                return;
            }
            let Some(el_ref) = ElementRef::wrap(node) else {
                return;
            };

            match tag.as_str() {
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                    let level = tag[1..].parse::<usize>().unwrap_or(2).min(5) + 1;
                    out.push_str("\n\n");
                    for _ in 0..level {
                        out.push('#');
                    }
                    out.push(' ');
                    render_children(node, out, ctx);
                    out.push_str("\n\n");
                }
                "p" => {
                    out.push_str(if ctx.in_blockquote { "\n\n> " } else { "\n\n" });
                    render_children(node, out, ctx);
                }
                "br" => {
                    out.push_str(if ctx.in_blockquote { "\n> " } else { "\n" });
                }
                "hr" => {
                    out.push_str("\n\n---\n\n");
                }
                "blockquote" => {
                    let prev = ctx.in_blockquote;
                    ctx.in_blockquote = true;
                    out.push_str("\n\n> ");
                    render_children(node, out, ctx);
                    ctx.in_blockquote = prev;
                    out.push_str("\n\n");
                }
                "strong" | "b" => {
                    let mut inner = String::new();
                    render_children(node, &mut inner, ctx);
                    let trimmed = inner.trim();
                    if !trimmed.is_empty() {
                        out.push_str("**");
                        out.push_str(trimmed);
                        out.push_str("**");
                    }
                }
                "em" | "i" => {
                    let mut inner = String::new();
                    render_children(node, &mut inner, ctx);
                    let trimmed = inner.trim();
                    if !trimmed.is_empty() {
                        out.push('*');
                        out.push_str(trimmed);
                        out.push('*');
                    }
                }
                "code" if !ctx.in_pre => {
                    out.push('`');
                    render_children(node, out, ctx);
                    out.push('`');
                }
                "pre" => {
                    let prev = ctx.in_pre;
                    ctx.in_pre = true;
                    out.push_str("\n\n```\n");
                    render_children(node, out, ctx);
                    ctx.in_pre = prev;
                    out.push_str("\n```\n\n");
                }
                "ul" => {
                    ctx.list_stack.push((false, 0));
                    out.push('\n');
                    render_children(node, out, ctx);
                    ctx.list_stack.pop();
                    out.push_str("\n\n");
                }
                "ol" => {
                    ctx.list_stack.push((true, 0));
                    out.push('\n');
                    render_children(node, out, ctx);
                    ctx.list_stack.pop();
                    out.push_str("\n\n");
                }
                "li" => {
                    let depth = ctx.list_stack.len().saturating_sub(1);
                    let indent = "  ".repeat(depth);
                    if let Some(last) = ctx.list_stack.last_mut() {
                        if last.0 {
                            last.1 += 1;
                            out.push_str(&format!("\n{}{}. ", indent, last.1));
                        } else {
                            out.push_str(&format!("\n{}- ", indent));
                        }
                    } else {
                        out.push_str("\n- ");
                    }
                    render_children(node, out, ctx);
                }
                "a" => {
                    let href = el_ref.value().attr("href").unwrap_or("").trim();
                    if href.is_empty() {
                        render_children(node, out, ctx);
                    } else {
                        let prev = ctx.in_link;
                        ctx.in_link = true;
                        let mut inner = String::new();
                        render_children(node, &mut inner, ctx);
                        ctx.in_link = prev;
                        let inner_clean = inner.trim();
                        if !inner_clean.is_empty() {
                            out.push('[');
                            out.push_str(inner_clean);
                            out.push_str("](");
                            out.push_str(href);
                            out.push(')');
                        }
                    }
                }
                "img" => {
                    let src = el_ref.value().attr("src").unwrap_or("").trim();
                    let alt = el_ref
                        .value()
                        .attr("alt")
                        .unwrap_or("")
                        .trim()
                        .replace('[', "(")
                        .replace(']', ")");
                    if !src.is_empty() {
                        if ctx.in_link {
                            out.push_str(&format!("![{}]({})", alt, src));
                        } else {
                            out.push_str(&format!("\n\n![{}]({})\n\n", alt, src));
                        }
                    }
                }
                _ => {
                    render_children(node, out, ctx);
                }
            }
        }
        _ => {}
    }
}

fn render_children(node: ego_tree::NodeRef<Node>, out: &mut String, ctx: &mut RenderCtx) {
    for child in node.children() {
        render_node(child, out, ctx);
    }
}

fn cleanup_markdown(raw: &str) -> String {
    let re_trailing = Regex::new(r"[ \t]+\n").unwrap();
    let re_empty_quote = Regex::new(r"\n>\s*\n").unwrap();
    let re_many_newlines = Regex::new(r"\n{3,}").unwrap();
    let re_stars_hr = Regex::new(r"(?m)^\s*\*{3,}\s*$").unwrap();
    let re_empty_bold = Regex::new(r"\*{4,}").unwrap();

    let s = re_trailing.replace_all(raw, "\n");
    let s = re_empty_quote.replace_all(&s, "\n\n");
    let s = re_many_newlines.replace_all(&s, "\n\n");
    let s = re_stars_hr.replace_all(&s, "---");
    let s = re_empty_bold.replace_all(&s, "");
    s.trim().to_string()
}

pub struct SourceEntry<'a> {
    pub title: &'a str,
    pub author: &'a str,
    pub type_: &'a str,
    pub platform: &'a str,
    pub date: &'a str,
    pub url: &'a str,
    pub body_md: &'a str,
    pub slug: &'a str,
    pub topics: &'a [String],
    pub tags: &'a [String],
    pub status: &'a str,
}

fn json_quote(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| format!("\"{}\"", value))
}

pub fn write_source(
    dest_dir: &Path,
    entry: &SourceEntry<'_>,
    overwrite: bool,
) -> Result<Option<PathBuf>, String> {
    fs::create_dir_all(dest_dir).map_err(|e| format!("create_dir_all failed: {e}"))?;
    let safe_date = if entry.date.len() >= 10 {
        &entry.date[..10]
    } else if entry.date.is_empty() {
        "undated"
    } else {
        entry.date
    };
    let slug_src = if entry.slug.is_empty() {
        entry.title
    } else {
        entry.slug
    };
    let path = dest_dir.join(format!("{}-{}.md", safe_date, slugify(slug_src, "post")));
    if path.exists() && !overwrite {
        return Ok(None);
    }

    let topics_str = entry
        .topics
        .iter()
        .map(|t| json_quote(t))
        .collect::<Vec<_>>()
        .join(", ");
    let tags_str = entry
        .tags
        .iter()
        .map(|t| json_quote(t))
        .collect::<Vec<_>>()
        .join(", ");

    let content = format!(
        "---\ntitle: {}\nauthor: {}\ntype: {}\nplatform: {}\ndate: {}\nurl: {}\ntopics: [{}]\ntags: [{}]\nstatus: {}\n---\n\n# {}\n\n{}\n",
        json_quote(entry.title),
        entry.author,
        entry.type_,
        entry.platform,
        safe_date,
        json_quote(entry.url),
        topics_str,
        tags_str,
        entry.status,
        entry.title,
        entry.body_md.trim()
    );

    fs::write(&path, content).map_err(|e| format!("write failed for {}: {e}", path.display()))?;
    Ok(Some(path))
}
