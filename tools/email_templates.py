"""Writes the Supabase code emails (supabase/templates/*.html) from one source.

Design chosen by abdallah on 11 Dec 2026: the Night look of the app, the
bilingual lockup (WAMEEDH over وميض), and the copper trace through the steps,
the code on the step it belongs to, in mineral blue (the one light).

Emails are built with tables and inline styles only, because Gmail and Outlook
drop positioning, classes and web fonts. Run: python tools/email_templates.py
Optional: --preview <dir> also writes one HTML file per email and language,
with a sample code, to look at in a browser.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LOGO = "https://raw.githubusercontent.com/attia-abdallah/wameedh-app/main/supabase/templates/wameedh-email-logo.png"

# Night tokens (identity/tokens/tokens.json).
PAGE, SURFACE, RAISED = "#080C12", "#121A26", "#1A2434"
INK, COPY, MUTED, LIGHT, COPPER = "#E5ECF5", "#A7B5C7", "#7F8DA0", "#B7D4FA", "#BF8C6E"

TEXT = {
    "en": {
        "dir": "ltr",
        "signup": ("Finish creating your account", ["Account created", "Email code", "Your profile"]),
        "recovery": ("Reset your password", ["Account found", "Email code", "New password"]),
        "lead": "Enter this code in the app. It works for 10 minutes.",
        "ignore_signup": "If you didn’t ask for it, you can ignore this email.",
        "ignore_recovery": "If you didn’t ask for it, you can ignore this email; your password stays the same.",
        "foot": "Wameedh Scientific Club, IGEE, University of Boumerdès",
    },
    "fr": {
        "dir": "ltr",
        "signup": ("Termine la création de ton compte", ["Compte créé", "Code e-mail", "Ton profil"]),
        "recovery": ("Réinitialise ton mot de passe", ["Compte trouvé", "Code e-mail", "Nouveau mot de passe"]),
        "lead": "Saisis ce code dans l’app. Il est valable 10 minutes.",
        "ignore_signup": "Si tu ne l’as pas demandé, ignore cet e-mail.",
        "ignore_recovery": "Si tu ne l’as pas demandé, ignore cet e-mail : ton mot de passe ne change pas.",
        "foot": "Club scientifique Wameedh, IGEE, Université de Boumerdès",
    },
    "ar": {
        "dir": "rtl",
        "signup": ("أكمل إنشاء حسابك", ["تم إنشاء الحساب", "رمز البريد", "ملفك"]),
        "recovery": ("أعد تعيين كلمة المرور", ["تم العثور على الحساب", "رمز البريد", "كلمة مرور جديدة"]),
        "lead": "أدخل هذا الرمز في التطبيق. صالح لمدة 10 دقائق.",
        "ignore_signup": "إن لم تطلبه، تجاهل هذه الرسالة.",
        "ignore_recovery": "إن لم تطلبه، تجاهل هذه الرسالة؛ كلمة مرورك لا تتغيّر.",
        "foot": "نادي وميض العلمي، IGEE، جامعة بومرداس",
    },
}


def font(lang):
    if lang == "ar":
        return "'IBM Plex Sans Arabic','IBM Plex Sans',Tahoma,Arial,sans-serif"
    return "'IBM Plex Sans',Arial,sans-serif"


def bar(height):
    """A piece of the trace: 2 px wide, centred in the 12 px column."""
    if not height:
        return ""
    return (f'<div style="width:2px;height:{height}px;background:{COPPER};margin:0 auto;'
            f'font-size:0;line-height:0">&nbsp;</div>')


def via(filled):
    """A via: 12 px across with a 2 px ring; the first step's is filled."""
    fill = COPPER if filled else SURFACE
    return (f'<div style="width:8px;height:8px;border:2px solid {COPPER};border-radius:6px;'
            f'background:{fill};margin:0 auto;font-size:0;line-height:0">&nbsp;</div>')


def step(i, label, body, last, lang):
    """One step: a head row (via and label), then, unless it is the last, a row
    whose middle column is the copper line down to the next via. The line is a
    2 px table column with a background, the one way every email app draws it."""
    current = i == 1
    weight, colour = ("600", INK) if current else ("400", MUTED)
    side = "right" if TEXT[lang]["dir"] == "rtl" else "left"
    gap = f"padding-{side}:14px"
    top = bar(4) if i else '<div style="height:4px;font-size:0;line-height:0">&nbsp;</div>'
    head = (f'<tr><td colspan="3" width="12" valign="top" style="width:12px;padding:0">'
            f'{top}{via(i == 0)}{bar(4) if not last else ""}</td>'
            f'<td valign="top" style="padding:0;{gap};font-size:14px;line-height:20px;'
            f'font-weight:{weight};color:{colour}">{label}</td></tr>')
    if last:
        return head
    pad = "6px 0 22px" if body else "0 0 18px"
    return head + (
        f'<tr><td width="5" style="width:5px;padding:0;font-size:0;line-height:0">&nbsp;</td>'
        f'<td width="2" bgcolor="{COPPER}" style="width:2px;padding:0;background:{COPPER};font-size:0;line-height:0">&nbsp;</td>'
        f'<td width="5" style="width:5px;padding:0;font-size:0;line-height:0">&nbsp;</td>'
        f'<td style="padding:{pad};{gap}">{body}</td></tr>')


def code_box(code):
    # The digits alone in their box, so a long press selects exactly the code.
    return (f'<table role="presentation" cellpadding="0" cellspacing="0" border="0" dir="ltr"><tr>'
            f'<td bgcolor="{RAISED}" style="background:{RAISED};border-radius:12px;padding:14px 20px;'
            f"font-family:'IBM Plex Mono',Menlo,Consolas,'Courier New',monospace;font-weight:500;"
            f'font-size:34px;line-height:40px;letter-spacing:6px;color:{LIGHT};'
            f'-webkit-user-select:all;user-select:all">{code}</td></tr></table>')


def body(kind, lang, code):
    t = TEXT[lang]
    title, steps = t[kind]
    ff = font(lang)
    lead = f'<div style="font-size:16px;line-height:24px;color:{COPY};margin:0 0 14px">{t["lead"]}</div>'
    rows = "".join(
        step(i, s, lead + code_box(code) if i == 1 else "", i == 2, lang) for i, s in enumerate(steps)
    )
    return f'''<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" bgcolor="{PAGE}" style="background:{PAGE}">
<tr><td align="center" style="padding:32px 16px">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" dir="{t["dir"]}" lang="{lang}" style="max-width:480px;font-family:{ff}">
<tr><td style="padding:0 4px 24px"><img src="{LOGO}" width="200" height="49" alt="Wameedh وميض" style="display:block;border:0;width:200px;height:auto"></td></tr>
<tr><td bgcolor="{SURFACE}" style="background:{SURFACE};border-radius:16px;padding:24px 22px">
<div style="font-size:24px;line-height:32px;font-weight:500;color:{INK};margin:0 0 20px">{title}</div>
<table role="presentation" cellpadding="0" cellspacing="0" border="0" width="100%">{rows}</table>
<div style="font-size:14px;line-height:20px;color:{MUTED};margin:22px 0 0">{t["ignore_" + kind]}</div>
</td></tr>
<tr><td style="padding:18px 4px 0;font-size:12px;line-height:18px;color:{MUTED}">{t["foot"]}</td></tr>
</table></td></tr></table>'''


def document(inner):
    return f'''<!DOCTYPE html>
<html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="color-scheme" content="dark"><meta name="supported-color-schemes" content="dark"></head>
<body style="margin:0;padding:0;background:{PAGE}">
{inner}
</body></html>
'''


def template(kind):
    # Supabase fills {{ .Token }}; .Data.lang is the language the person signed up in.
    parts = ["{{ $l := or .Data.lang \"en\" }}", "{{ if eq $l \"ar\" }}", body(kind, "ar", "{{ .Token }}"),
             "{{ else if eq $l \"fr\" }}", body(kind, "fr", "{{ .Token }}"), "{{ else }}",
             body(kind, "en", "{{ .Token }}"), "{{ end }}"]
    head = ("<!-- Generated by tools/email_templates.py: edit that file, not this one. -->\n")
    return head + document("\n".join(parts))


def main():
    out = ROOT / "supabase" / "templates"
    for kind, name in [("signup", "confirmation.html"), ("recovery", "recovery.html")]:
        (out / name).write_text(template(kind), encoding="utf-8", newline="\n")
    if "--preview" in sys.argv:
        d = Path(sys.argv[sys.argv.index("--preview") + 1])
        d.mkdir(parents=True, exist_ok=True)
        for kind in ("signup", "recovery"):
            for lang in TEXT:
                (d / f"{kind}-{lang}.html").write_text(document(body(kind, lang, "482193")), encoding="utf-8")


if __name__ == "__main__":
    main()
