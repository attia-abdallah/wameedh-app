"""Writes the Supabase code emails (supabase/templates/*.html) from one source.

Design chosen by abdallah on 11 Dec 2026, in the light look (Frostlight) since
24 Dec ("most ppl have there email in white"): the
bilingual lockup (WAMEEDH over وميض), and the copper trace through the steps,
the code on the step it belongs to, in mineral blue (the one light).

Every size comes from the identity guide: the type scale (section 4, Arabic one
step larger), the 4 pt spacing grid and the radius scale (section 5), the trace
(section 6: line 2, via 12 with a 2 ring, filled for the start and for "here",
open for next), and the logo at its minimum (capitals at least 20 px tall) with
its clear space (section 2).

Emails are built with tables and inline styles only, because Gmail and Outlook
drop positioning, classes and web fonts. Run: python tools/email_templates.py
Optional: --preview <dir> also writes one HTML file per email and language,
with a sample code, to look at in a browser.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LOGO = "https://raw.githubusercontent.com/attia-abdallah/wameedh-app/main/supabase/templates/wameedh-email-logo-light.png"
# The lockup is 1600 x 388; WAMEEDH's capitals are 173 of those 388 px tall.
# At 224 px wide they are 24 px tall, above the 20 px minimum. The file is 2x,
# on the page's colour: an email app that darkens emails would hide dark letters.
LOGO_W, LOGO_H = 224, 54

# Frostlight tokens (identity/tokens/tokens.json).
PAGE, SURFACE, RAISED = "#EEF2F8", "#FBFCFE", "#E3E9F2"
INK, COPY, MUTED, LIGHT, COPPER = "#0B1422", "#3E4C5E", "#566578", "#1D4ED8", "#85533F"
HAIRLINE = "#E8EAED"  # the hairline token (#0B1422 at 8%) over Surface, flattened for email

# Type scale (size, line height): Latin, then Arabic one step larger.
SCALE = {
    "title": {"latin": (24, 32), "ar": (25, 34)},
    "body": {"latin": (16, 24), "ar": (17, 29)},
    "label": {"latin": (14, 20), "ar": (15, 22)},
    "caption": {"latin": (12, 16), "ar": (13, 20)},
}

TEXT = {
    "en": {
        "dir": "ltr",
        "signup": ("Finish creating your account", ["Account created", "Email code", "Your profile"]),
        "recovery": ("Reset your password", ["Account found", "Email code", "New password"]),
        "lead": "Enter this code in the app. It works for 10 minutes.",
        "preheader": "{code} is your Wameedh code. It works for 10 minutes.",
        "ignore_signup": "If you didn’t ask for it, you can ignore this email.",
        "ignore_recovery": "If you didn’t ask for it, you can ignore this email; your password stays the same.",
        "foot": "Wameedh Scientific Club, IGEE, University of Boumerdès",
    },
    "fr": {
        "dir": "ltr",
        "signup": ("Termine la création de ton compte", ["Compte créé", "Code e-mail", "Ton profil"]),
        "recovery": ("Réinitialise ton mot de passe", ["Compte trouvé", "Code e-mail", "Nouveau mot de passe"]),
        "lead": "Saisis ce code dans l’app. Il est valable 10 minutes.",
        "preheader": "{code} est ton code Wameedh. Il est valable 10 minutes.",
        "ignore_signup": "Si tu ne l’as pas demandé, ignore cet e-mail.",
        "ignore_recovery": "Si tu ne l’as pas demandé, ignore cet e-mail : ton mot de passe ne change pas.",
        "foot": "Club scientifique Wameedh, IGEE, Université de Boumerdès",
    },
    "ar": {
        "dir": "rtl",
        "signup": ("أكمل إنشاء حسابك", ["تم إنشاء الحساب", "رمز البريد", "ملفك"]),
        "recovery": ("أعد تعيين كلمة المرور", ["تم العثور على الحساب", "رمز البريد", "كلمة مرور جديدة"]),
        "lead": "أدخل هذا الرمز في التطبيق. صالح لمدة 10 دقائق.",
        "preheader": "رمز وميض الخاص بك: {code}. صالح لمدة 10 دقائق.",
        "ignore_signup": "إن لم تطلبه، تجاهل هذه الرسالة.",
        "ignore_recovery": "إن لم تطلبه، تجاهل هذه الرسالة؛ كلمة مرورك لا تتغيّر.",
        "foot": "نادي وميض العلمي، IGEE، جامعة بومرداس",
    },
}


def font(lang):
    if lang == "ar":
        return "'IBM Plex Sans Arabic','IBM Plex Sans',Tahoma,Arial,sans-serif"
    return "'IBM Plex Sans',Arial,sans-serif"


def type_(role, lang):
    size, line = SCALE[role]["ar" if lang == "ar" else "latin"]
    return f"font-size:{size}px;line-height:{line}px"


NIL = "font-size:0;line-height:0"


def bar(height):
    """A piece of the trace: 2 px wide, centred in the 12 px column."""
    return f'<div style="width:2px;height:{height}px;background:{COPPER};margin:0 auto;{NIL}">&nbsp;</div>'


def space(height):
    return f'<div style="height:{height}px;{NIL}">&nbsp;</div>'


def via(filled):
    """A via: 12 px across with a 2 px ring; filled for the start and for "here"."""
    fill = COPPER if filled else SURFACE
    return (f'<div style="width:8px;height:8px;border:2px solid {COPPER};border-radius:6px;'
            f'background:{fill};margin:0 auto;{NIL}">&nbsp;</div>')


def step(i, label, body, last, lang):
    """One step: a head row (via and label), then, unless it is the last, a row
    whose middle column is the copper line down to the next via. The line is a
    2 px table column with a background, the one way every email app draws it."""
    colour = INK if i == 1 else MUTED
    side = "right" if TEXT[lang]["dir"] == "rtl" else "left"
    gap = f"padding-{side}:16px"
    line = SCALE["label"]["ar" if lang == "ar" else "latin"][1]
    above = (line - 12) // 2
    below = line - 12 - above
    head = (f'<tr><td colspan="3" width="12" valign="top" style="width:12px;padding:0">'
            f'{bar(above) if i else space(above)}{via(i < 2)}{bar(below) if not last else ""}</td>'
            f'<td valign="top" style="padding:0;{gap};{type_("label", lang)};font-weight:500;'
            f'color:{colour}">{label}</td></tr>')
    if last:
        return head
    pad = "4px 0 24px" if body else "0 0 16px"
    return head + (
        f'<tr><td width="5" style="width:5px;padding:0;{NIL}">&nbsp;</td>'
        f'<td width="2" bgcolor="{COPPER}" style="width:2px;padding:0;background:{COPPER};{NIL}">&nbsp;</td>'
        f'<td width="5" style="width:5px;padding:0;{NIL}">&nbsp;</td>'
        f'<td style="padding:{pad};{gap}">{body}</td></tr>')


def code_box(code):
    # The digits alone in their box, so a long press selects exactly the code.
    # Plex Mono is the identity's font for codes people copy; 32/40 is the Large title step.
    return (f'<table role="presentation" cellpadding="0" cellspacing="0" border="0" dir="ltr"><tr>'
            f'<td bgcolor="{RAISED}" style="background:{RAISED};border-radius:12px;padding:12px 20px;'
            f"font-family:'IBM Plex Mono',Menlo,Consolas,'Courier New',monospace;font-weight:500;"
            f'font-size:32px;line-height:40px;letter-spacing:8px;color:{LIGHT};'
            f'-webkit-user-select:all;user-select:all">{code}</td></tr></table>')


def body(kind, lang, code):
    t = TEXT[lang]
    title, steps = t[kind]
    ff = font(lang)
    lead = f'<div style="{type_("body", lang)};color:{COPY};margin:0 0 16px">{t["lead"]}</div>'
    rows = "".join(
        step(i, s, lead + code_box(code) if i == 1 else "", i == 2, lang) for i, s in enumerate(steps)
    )
    pre = t["preheader"].replace("{code}", code)
    return f'''<div style="display:none;max-height:0;overflow:hidden;opacity:0;color:{PAGE}">{pre}</div>
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" bgcolor="{PAGE}" style="background:{PAGE}">
<tr><td align="center" style="padding:40px 16px 48px">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" dir="{t["dir"]}" lang="{lang}" style="max-width:560px;font-family:{ff}">
<tr><td style="padding:0 8px 32px"><img src="{LOGO}" width="{LOGO_W}" height="{LOGO_H}" alt="Wameedh وميض" style="display:block;border:0;width:{LOGO_W}px;height:auto"></td></tr>
<tr><td bgcolor="{SURFACE}" style="background:{SURFACE};border-radius:16px;padding:32px 24px">
<div style="{type_("title", lang)};font-weight:500;color:{INK};margin:0 0 24px">{title}</div>
<table role="presentation" cellpadding="0" cellspacing="0" border="0" width="100%">{rows}</table>
<div style="height:1px;background:{HAIRLINE};margin:32px 0 16px;{NIL}">&nbsp;</div>
<div style="{type_("label", lang)};color:{MUTED}">{t["ignore_" + kind]}</div>
</td></tr>
<tr><td style="padding:24px 8px 0;{type_("caption", lang)};color:{MUTED}">{t["foot"]}</td></tr>
</table></td></tr></table>'''


def document(inner):
    return f'''<!DOCTYPE html>
<html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="color-scheme" content="light"><meta name="supported-color-schemes" content="light">
<title>Wameedh</title>
<link href="https://fonts.googleapis.com/css2?family=IBM+Plex+Mono:wght@500&amp;family=IBM+Plex+Sans+Arabic:wght@400;500&amp;family=IBM+Plex+Sans:wght@400;500&amp;display=swap" rel="stylesheet">
</head>
<body style="margin:0;padding:0;background:{PAGE}">
{inner}
</body></html>
'''


def template(kind):
    # Supabase fills {{ .Token }}; .Data.lang is the language the person signed up in.
    parts = ["{{ $l := or .Data.lang \"en\" }}", "{{ if eq $l \"ar\" }}", body(kind, "ar", "{{ .Token }}"),
             "{{ else if eq $l \"fr\" }}", body(kind, "fr", "{{ .Token }}"), "{{ else }}",
             body(kind, "en", "{{ .Token }}"), "{{ end }}"]
    head = "<!-- Generated by tools/email_templates.py: edit that file, not this one. -->\n"
    return head + document("\n".join(parts))


def ascii_only(html):
    """Every letter outside ASCII as an HTML entity, so the template survives
    any copy and paste (Windows PowerShell reads files as ANSI and broke the
    Arabic and the accents on 11 Dec) and every email app shows the same letters."""
    return "".join(c if ord(c) < 128 else f"&#x{ord(c):X};" for c in html)


def main():
    out = ROOT / "supabase" / "templates"
    for kind, name in [("signup", "confirmation.html"), ("recovery", "recovery.html")]:
        (out / name).write_text(ascii_only(template(kind)), encoding="ascii", newline="\n")
    if "--preview" in sys.argv:
        d = Path(sys.argv[sys.argv.index("--preview") + 1])
        d.mkdir(parents=True, exist_ok=True)
        for kind in ("signup", "recovery"):
            for lang in TEXT:
                (d / f"{kind}-{lang}.html").write_text(document(body(kind, lang, "482193")), encoding="utf-8")


if __name__ == "__main__":
    main()
