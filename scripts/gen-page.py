"""Draws a mail that was made up for it, for the picture in the README: assets/page.png.

python scripts/gen-page.py        (needs mailslit, pypdfium2 and Pillow)
"""

import pathlib
import sys

import pypdfium2

import mailslit

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "docs" / "spec" / "tools"))

from mkmsg import build  # noqa: E402

CELL = "padding:6px 10px;border-bottom:1px solid #d9d4e0"
ROWS = [
    ("Oak shelf, 90 cm", "2", "148.00"),
    ("Brass hooks", "12", "31.20"),
    ("Delivery", "", "9.90"),
]
HTML = f"""<body style="font-family:Arial;font-size:10.5pt;color:#17151f">
<div style="background:#9d174d;color:white;border-radius:10px;padding:14px 18px">
<span style="font-size:17pt"><b>Your offer</b></span><br>valid until 31 January</div>
<p>Dear Ms Novák,</p>
<p>thank you for your visit. This is what we talked about:</p>
<table style="border-collapse:collapse" width="100%">
<tr style="background:#f3e8ee"><th align="left" style="{CELL}">Item</th>
<th align="right" style="{CELL}">Pieces</th><th align="right" style="{CELL}">Euro</th></tr>
{
    "".join(
        f'<tr><td style="{CELL}">{a}</td><td align="right" style="{CELL}">{b}</td>'
        f'<td align="right" style="{CELL}">{c}</td></tr>'
        for a, b, c in ROWS
    )
}</table>
<ul><li>The shelf takes <b>three weeks</b>.<li>Hooks are in stock.</ul>
<p><a href="https://example.org/offer" style="display:inline-block;background:#115e59;color:white;
text-decoration:none;padding:8px 18px;border-radius:6px">Accept the offer</a></p>
<p>Kind regards<br><i>Émile, Workshop Example</i></p></body>"""
RECIPE = {
    "props": [
        ["001A001F", "IPM.Note"],
        ["340D0003", 0x40000],
        ["0037001F", "Your offer"],
        ["0C1A001F", "Workshop Example"],
        ["0C1F001F", "workshop@example.org"],
        ["0E04001F", "Jana Novák"],
        ["10130102", {"text": HTML}],
        ["3FDE0003", 65001],
    ]
}

with mailslit.openMsg(build(RECIPE)) as msg:
    page = pypdfium2.PdfDocument(msg.getSavePdfBody())[0]
picture = page.render(scale=1.6).to_pil().convert("P", palette=1, colors=64)
width, height = picture.size
picture.crop((0, 0, width, int(height * 0.47))).save(ROOT / "assets" / "page.png", optimize=True)
