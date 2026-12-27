---
name: c4
description: Create or update the Mermaid C4 container diagram under an "## Architecture" heading in the README.md of a service or channel. Use as `/c4 <path-to-project-dir>` for directories under src/services/ or src/channels/.
argument-hint: <path-to-project-dir>
---

# /c4

Maintain a Mermaid C4 (level 2, container) diagram in the main `README.md` of one project.

## Input

`$ARGUMENTS` is a project directory, for example `src/services/customer` or `src/channels/web`.

Stop and tell the user if the path:
- is not a direct child of `src/services/` or `src/channels/`, or
- has no `Cargo.toml`.

Do not touch any other file.

## Steps

1. **Read the project.** Gather facts from the code; never invent containers or relations.
   - `Cargo.toml` (name, workspace deps), `src/main.rs` or `src/bin/*.rs` (config, listeners, wiring).
   - Entry points: HTTP routes, gRPC services (`.proto`), CLI, background consumers.
   - Layers or modules that act as containers (e.g. domain, application, infrastructure, interface).
   - External dependencies: databases (`sqlx`, `rusqlite`), brokers (`lapin`, `buckme-messaging`), other BuckMe services, and the `compose.yml` images.
   - Who calls it (users, other services) and who consumes its events.
2. **Find the README.** Use `<dir>/README.md`. If it is missing, create it with a title only.
3. **Find the section.** Look for a level 2 heading `## Architecture` containing a ```` ```mermaid ```` block that starts with `C4Container`.
   - **Absent:** append the heading, one sentence naming the C4 level, and the diagram at the end of the README.
   - **Present:** compare the diagram with step 1. Add missing containers, systems and relations. Fix wrong or stale ones. Remove those that no longer exist in the code. Keep existing ids, titles and wording where still correct. If nothing differs, change nothing and say so.
4. **Write the diagram** with Mermaid C4 syntax:
   - `C4Container`, a `title`, `Person` / `System_Ext` for outside actors, a `System_Boundary` for the project.
   - `Container`, `ContainerDb`, `ContainerQueue` with a technology and a short description.
   - `Rel(from, to, "label", "protocol")` for every relation. Use ids that are unique and have no spaces.
   - Keep to one diagram. Do not add other C4 levels.
5. **Preserve the rest** of the README byte for byte, except the Architecture section.

## Output

One or two lines: the file touched, and whether the diagram was created, updated (list what changed), or already current.
