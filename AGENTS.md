# Agent Instructions

This repository is the FTUSA source bank. It stores writing about free time and the reduction of the workweek. People open an agent here to find quotes, check claims, and draft outreach quickly.

Read this file before you answer any question in this repository.

## Repository Layout

```text
sources/<author>/profile.md   Who the author is, core claims, key terms, where they publish
sources/<author>/catalog.md   One line per source file (generated, do not edit)
sources/<author>/<type>/      Original text, one file per source
sources/various/              One-time articles from authors with fewer than three entries
topics/index.md               The controlled list of topic tags
topics/<topic>.md             Briefs that summarize a topic across authors
outreach/                     Message templates and drafts
indexes/                      Generated lookup lists and catalog.jsonl
templates/                    Blank templates for new files
tools/ft-bank/                Rust CLI for indexing and ingest
```

## How to Find Information

1. Read `indexes/by-author.md` and the relevant `sources/<author>/profile.md` to learn who covers the subject.
2. Search `indexes/catalog.jsonl` for titles, dates, tags, and topics. Each line describes one source file.
3. Search the full text with `grep -ril "<phrase>" sources/` when the catalog does not find the subject.
4. Read only the files that match. Do not load a whole author folder into context.

## Rules for Answers

1. Cite every claim with the file path and the original `url` from the frontmatter.
2. Quote exactly. If you paraphrase, say that the text is a paraphrase.
3. Attribute each view to its author. Do not merge different authors into one position.
4. If the repository does not contain an answer, say so. Do not fill the gap from memory without a clear label.
5. Write in plain English with short sentences. Put the answer in the first sentence.

## Rules for Changes

1. Do not change the wording of original text in `sources/`. You can fix broken Markdown formatting only.
2. Put summaries, briefs, and analysis in `topics/` or `outreach/`, never inside a source file.
3. Use only topic tags from `topics/index.md`. If a new topic is necessary, add it to `topics/index.md` first.
4. After you add or change source files, run `cargo run --manifest-path tools/ft-bank/Cargo.toml -- index` (or `ft-bank index` if installed) and inspect `indexes/problems.md`.

## Frontmatter Fields

Every source file starts with this block:

```yaml
---
title: "Exact title of the source"
author: jehu
type: post
platform: wordpress
date: 2015-06-11
url: "https://example.com/original"
topics: ["working-hours"]
tags: ["original tags from the platform"]
status: exact
---
```

- `author`: The folder name under `sources/`, in lowercase with hyphens.
- `type`: One of `post`, `article`, `tweet`, `book`, `chapter`, `transcript`, `video`, `study`.
- `topics`: Controlled tags from `topics/index.md`.
- `tags`: Free tags copied from the original platform.
- `status`: `exact` when the text and link are verified, `needs-source` when they are not.
