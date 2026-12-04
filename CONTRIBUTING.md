# How to Add a Source

You can add a source in the GitHub web browser without Git commands.

## Pick the Folder

- If the author already has a folder in `sources/`, use that folder.
- If the author has fewer than three entries, put the file in `sources/various/`.
- When an author in `sources/various/` reaches three entries, create `sources/<author>/`, move the files, and add a `profile.md` from `templates/author-profile.md`.

Inside an author folder, put each file in a subfolder named for its type, such as `posts/`, `articles/`, `tweets/`, or `transcripts/`. For a whole book, create one folder for the book and one file per chapter.

## Add the File

1. Copy the text of `templates/source-entry.md`.
2. Name the new file with the date and a short topic, such as `2024-03-30-tutt-kirigin-interview.md`.
3. Fill in every frontmatter field. Put double quotes around the title and the URL.
4. Pick `topics` only from `topics/index.md`.
5. Paste the original text under the heading without changes.
6. Commit the file and open a pull request.

## Rules

- Store one source per file. For a Twitter thread, store the full thread in one file.
- Keep quotes exact. Put your own notes in `topics/` or `outreach/`, not in the source file.
- Set `status: needs-source` if you do not have the original link.
- A maintainer runs `cargo run --manifest-path tools/ft-bank/Cargo.toml -- index` after each merge to rebuild the catalogs.
