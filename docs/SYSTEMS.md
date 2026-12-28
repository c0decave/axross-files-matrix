**English** · [Deutsch](SYSTEMS_de.md) · [Polski](SYSTEMS_pl.md) · [Español](SYSTEMS_es.md)

# Other systems and opening files

Back to the [full README](README-full.md#other-systems-and-opening).

## The Teleport menu (T)

Lists every connection saved in axross's connection manager with protocol,
host and state (not open, connecting, walking, open, failed with the
reason); its filter searches systems, islands, districts, spots and hits at
once.

- *go* connects through axross's MCP server (started read-only with its
  `remote` tool group; Sources shows the command), raises the island at once
  ("connecting…") and flies there.
- A connect has a time limit; *cancel* or Esc gives it up; a failure stays
  on the island and in the menu with *retry*.
- Protocols come from axross's registry at run time; each family (shell
  logins, shares, cloud stores, phones, mail, databases, version control)
  has its sign and colour, others a generic look.
- A backend without sizes gets equal footprints and says so; mail stores,
  databases and slow backends are read folder by folder as you come near.
- A saved spot inside a system opens it again. *close* ends a system;
  axross's server keeps at most 8 open (the window offers to close the one
  visited longest ago).
- **No password is asked for or kept.** A system needing one says "needs
  unlocking in axross" and opens axross's connection manager
  (`axross --connection-manager=NAME`).

## Opening

| Action | What it does |
|---|---|
| *Open in axross* (O) | `axross -- PATH`, for a remote backend `axross --profile=NAME -- PATH`; it asks axross once whether it takes a path - an older axross is said to be too old, nothing else started |
| *Show in file manager* | opens the file's folder and runs nothing |
| *Open* (Shift+O) | hands the file to the system's default program |

- Everyday files (text, code, documents, archives, pictures, sound, video,
  PDFs) open at once when their first bytes match their name.
- It **asks first** (and offers the file manager) for:
  - programs, scripts, desktop entries, shortcuts, executables;
  - links, pipes, devices;
  - content under a false name (a web page called `.png`);
  - anything on removable or network media;
  - unknown types (which can be told not to ask again; *Settings › Opening*
    undoes that).

## With axross

[axross](https://github.com/c0decave/axross) is the file manager this city
belongs to. With **axross 0.15.186 or newer**:

| What | How | Needs |
|---|---|---|
| Other systems as islands | axross's MCP server lists its backends and saved connections; Teleport (T) opens them (read-only, no secret asked for or kept) | the MCP server |
| *Open in axross* (O) | `axross -- PATH`; for a system `axross --profile=NAME -- PATH` | axross 0.15.186+ on the PATH |
| Unlocking a system | `axross --connection-manager=NAME` opens the connection manager, where the password is stored | axross 0.15.186+ |

The MCP server is found in this order (never through a shell):

1. the command in *Settings › Server command*;
2. `axross-headless-mcp` on the PATH (`pip install axross-headless-mcp`);
3. `axross --mcp-server` (axross itself);
4. `uvx --offline axross-headless-mcp` (a package uv already has; Settings
   can let uv fetch it).

- *Sources* says what was found: the axross program and whether it opens
  paths, the server's name, version, tool count and command - or how to
  install it.
- A server that ends is started again (after 2, 4, 8 ... s) and the open
  systems reopen on their islands.
- One that keeps ending within a minute of its start is left after five
  tries (*try again* in Sources).
