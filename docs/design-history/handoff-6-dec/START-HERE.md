# Start here

This folder replaces every Wameedh file you downloaded before (the handoff pack, the vision, the design rules, the identity pack). Delete the old ones so nothing outdated gets mixed in. Version of 6 Dec 2026.

## Steps (Windows)
1. Unzip `wameedh-claude-code.zip` on your Desktop. You get a folder `wameedh` with `CLAUDE.md` directly inside it.
2. Open **PowerShell** and go into it:
   `cd $HOME\Desktop\wameedh`
3. If Claude Code isn't installed yet:
   `irm https://claude.ai/install.ps1 | iex`
4. Connect Figma to Claude Code (once):
   `claude mcp add --transport http figma https://mcp.figma.com/mcp`
5. Start Claude Code in the folder:
   `claude`
6. Type `/mcp`, pick **figma**, and sign in with your university Figma account in the browser window that opens.
7. Open `FIRST-MESSAGE.txt`, copy all of it, paste it into Claude Code and press Enter.

Claude Code reads `CLAUDE.md` by itself every time you start it in this folder, so it always knows the rules and decisions.

## What's inside
| Folder | What |
|---|---|
| `CLAUDE.md` | The rules and every locked decision (Claude Code reads it automatically) |
| `FIRST-MESSAGE.txt` | What to type first |
| `docs/` | Your vision, the design rules, your radius rule and the unslop skill, design history, Ayoub's logistics notes |
| `identity/` | Identity guide and visual sheet, tokens, logos, brushed copper texture, the chosen wordmark and lockups |
| `reference/` | The current workshops app's code (no secret files) and screenshots, read-only |

## Still open
- The final Google account for uploads (yours is the placeholder).
- The rest of section 20 in `docs/your-vision.md`.
