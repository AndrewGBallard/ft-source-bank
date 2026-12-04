# FT Source Bank

This repository collects writing about free time and the reduction of the workweek in one place for the Free Time movement. You can use it as a library, or you can open an AI agent in this folder and ask it questions.

## Use It as a Library

- Start with [indexes/by-author.md](indexes/by-author.md) to see who is in the bank.
- Read an author's `profile.md` for a short introduction.
- Browse an author's `catalog.md` for every source by date.
- Use [indexes/by-topic.md](indexes/by-topic.md) to find sources by subject.

## Use It With an Agent

Open this folder in Claude Code, Gemini CLI, Cursor, Codex, or another agent tool. The agent reads [AGENTS.md](AGENTS.md) and follows its rules for search and citations.

Example questions:

- "What has Jehu written about inflation and shorter hours? Quote him with links."
- "Find three sources I can send to a parents group written in plain everyday language."
- "Draft a short message for a student club with two cited facts on the workweek."

## Layout

```text
ft-source-bank/
├── AGENTS.md         Rules for AI agents
├── sources/          Original texts, one folder per author
│   ├── jehu/
│   ├── swt-initiative/
│   ├── zer0h0urs/
│   └── various/
├── topics/           Topic tags and cross-author briefs
├── outreach/         Message templates
├── indexes/          Generated lookup lists
├── templates/        Blank templates
└── tools/ft-bank/    Rust CLI for indexing and ingest
```

## Current Contents

| Author | Sources | Years |
| --- | --- | --- |
| Jehu | 902 posts | 2013 to 2026 |
| Shorter Work-Time Group (`swt-initiative`) | 5 articles | 1996 to 1997 |
| zer0h0urs (Z) | 167 posts | 2020 to 2026 |

Read [CONTRIBUTING.md](CONTRIBUTING.md) to add a source.
