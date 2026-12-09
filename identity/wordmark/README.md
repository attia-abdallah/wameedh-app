# Wameedh wordmark

Chosen by abdallah on 6 Dec 2026: a simple classic serif WAMEEDH, like the club website, with a matching Naskh وميض.

| File | Use |
|---|---|
| `wordmark-latin-*` | WAMEEDH alone |
| `wordmark-arabic-*` | وميض alone |
| `lockup-horizontal-*` | Mark + WAMEEDH (default) |
| `lockup-bilingual-*` | Mark + WAMEEDH over وميض |
| `lockup-arabic-*` | وميض + mark on the right (Arabic layouts) |

Colours: `ondark` #E5ECF5, `onlight` #0B1422, `white`, `black`. SVG masters, PNG at 1600 px wide.

Rules: never retype the name in a font; below 20 px cap height use the mark alone; no glow, gradient or effect on the name. The serif is for this artwork only.

Built from Tinos (Apache 2.0) tracked −80 and emboldened 1.6%, and Amiri (SIL OFL). Rebuild: `python3 serif_build.py <out-dir>` (needs fonttools, uharfbuzz, cairosvg and the two font files). The app admin can swap these files later.
