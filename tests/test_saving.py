"""Saving what nobody should be able to abuse: names, links, sizes and depths."""

import base64
import io
import os
import tracemalloc
import warnings
import zipfile
from pathlib import Path

import pytest

import mailslit
from mailslit.enums import SaveType

from cases import build

NOTE = [["001A001F", "IPM.Note"], ["340D0003", 262144]]
FILE = [["37050003", 1], ["37010102", {"text": "x"}]]


def mail(*names, subject="s", body="b", **more):
    attached = [{"props": [*FILE, ["3707001F", name]]} for name in names]
    props = [*NOTE, ["0037001F", subject], ["1000001F", body]]
    return mailslit.openMsg(build({"props": props, "attachments": attached, **more}))


BAD_NAMES = [
    "../out.txt", "../../../../etc/passwd", "/etc/passwd", "..\\..\\out.txt", "C:\\out.txt",
    "\\\\server\\share\\out.txt", "a/../../b", "..", ".", "", " ", "...", ".. ", "a\0b", "a\nb",
    "file:///etc/passwd", "~/x", "-rf", "x" * 400, "\u00e9" * 300, "\u202etxt.exe", "a:b",
    "CON", "con.txt", "NUL.", "aux.tar.gz", "COM1", "lpt9.log", "message.txt", "MESSAGE.TXT",
    "header.txt", "\ud800", "x.", "a" * 250 + ".docx",
    "a." + "e" * 400, "a\x01\x1fb", " .", "x. . ",
]  # fmt: skip


def files_below(folder):
    return [path for path in folder.rglob("*") if path.is_file()]


@pytest.mark.parametrize("name", BAD_NAMES, ids=ascii)
def test_a_name_stays_in_the_folder(name, tmp_path):
    inside = tmp_path / "a" / "b" / "c"
    inside.mkdir(parents=True)
    item = mail(name, name, subject=name or "s")
    kind, folder = item.save(customPath=inside)
    assert kind == SaveType.FOLDER
    assert os.path.realpath(folder).startswith(os.path.realpath(inside) + os.sep)
    found = files_below(tmp_path)
    assert len(found) == 3
    assert all(path.parent == inside / os.path.basename(folder) for path in found)
    assert (inside / os.path.basename(folder) / "message.txt").read_text().startswith("Subject")


def test_names_that_windows_cannot_keep():
    from mailslit._targets import windows_name

    given = ["a\nb", "x.", "x. .", "...", "NUL", "nul.txt", "Com1 .x", "COM10", "a.NUL"]
    kept = ["ab", "x", "x", "_", "_NUL", "_nul.txt", "_Com1 .x", "COM10", "a.NUL"]
    assert [windows_name(name) for name in given] == kept


@pytest.mark.parametrize("name", BAD_NAMES, ids=ascii)
def test_a_name_stays_in_the_archive_too(name, tmp_path):
    mail(name, name, subject=name or "s").save(zip=tmp_path / "z.zip")
    with zipfile.ZipFile(tmp_path / "z.zip") as archive:
        names = archive.namelist()
        assert archive.testzip() is None
    assert len(set(names)) == len(names) == 3
    for member in names:
        folder, last = member.split("/")
        assert not {folder, last} & {"", ".", ".."}
        assert not set(member) & set("\\:\0")


@pytest.mark.skipif(os.name == "nt", reason="making links needs rights there")
def test_links_are_not_followed(tmp_path):
    secret = tmp_path / "secret"
    secret.write_text("keep")
    target = tmp_path / "t"
    target.mkdir()
    (target / "a.txt").symlink_to(secret)
    (target / "b.txt").symlink_to(tmp_path / "absent")
    mail("a.txt", "b.txt").saveAttachments(customPath=target)
    assert secret.read_text() == "keep"
    assert not (tmp_path / "absent").exists()
    assert (target / "a (2).txt").read_text() == (target / "b (2).txt").read_text() == "x"


def nested(depth):
    recipe = {"props": [*NOTE, ["0037001F", "s"], ["1000001F", "b"]]}
    for _ in range(depth):
        inner = {"props": [["37050003", 5]], "msg": recipe}
        recipe = {"props": [*NOTE, ["0037001F", "s"], ["1000001F", "b"]], "attachments": [inner]}
    return build(recipe)


def test_messages_in_messages_are_all_saved(tmp_path):
    kind, _ = mailslit.openMsg(nested(20)).save(customPath=tmp_path)
    assert kind == SaveType.FOLDER
    assert len(files_below(tmp_path)) == 21


def test_bodies_that_grow_stay_in_proportion():
    """Every character of a text becomes at most six in HTML; nothing multiplies beyond that."""
    item = mail(body="&<>\"'" * 200_000)
    tracemalloc.start()
    try:
        html = item.getSaveHtmlBody()
        _, most = tracemalloc.get_traced_memory()
    finally:
        tracemalloc.stop()
    assert len(html) < 8_000_000
    assert most < 64_000_000


def test_a_page_asks_nobody_for_anything(monkeypatch):
    import socket

    monkeypatch.setattr(socket, "socket", None)
    html = (
        b"<img src='http://x.invalid/a.png'><link rel=stylesheet href='http://x.invalid/a.css'>"
        b"<script>document.write('run')</script><iframe src='file:///etc/passwd'></iframe>"
        b"<img src='file:///etc/passwd'>text"
    )
    props = [*NOTE, ["0037001F", "s"], ["10130102", {"text": html.decode()}]]
    pdf = mailslit.openMsg(build({"props": props})).getSavePdfBody()
    assert pdf.startswith(b"%PDF-")
    assert b"x.invalid" not in pdf and b"root:" not in pdf


def test_missing_fonts_are_named():
    item = mail(body="\u0915\u0916 \u05d0 text")
    with pytest.warns(mailslit.MissingFontWarning, match="Devanagari, Hebrew"):
        item.getSavePdfBody(fonts=[])
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        mail(body="text").getSavePdfBody(fonts=[])


def test_an_attached_message_keeps_its_named_properties():
    place = {"guid": "00062002-0000-0000-C000-000000000046", "id": 0x8208, "type": "001F"}
    inner = {"props": [["001A001F", "IPM.Appointment"], ["340D0003", 262144]]}
    inner["named"] = [{**place, "value": "Room 1"}]
    outer = {"props": NOTE, "attachments": [{"props": [["37050003", 5]], "msg": inner}]}
    item = mailslit.openMsg(build(outer)).attachments[0].data
    assert item.location == "Room 1"
    alone = mailslit.openMsg(item.exportBytes())
    assert alone.location == "Room 1"
    sink = io.BytesIO()
    alone.export(sink)
    assert mailslit.openMsg(sink.getvalue()).location == "Room 1"


def test_pictures_of_all_mails_in_a_mail_share_one_allowance(tmp_path, monkeypatch):
    """The allowance is made small here, so that small pictures reach its end."""
    data = Path(__file__).parents[1] / "crates/pdf-pages/tests/data"

    def item(name, **more):
        picture = base64.b64encode((data / name).read_bytes()).decode()
        html = f"<img src='data:image/png;base64,{picture}'>text"
        props = [*NOTE, ["0037001F", "s"], ["10130102", {"text": html}]]
        return {"props": props, **more}

    inner = {"props": [["37050003", 5]], "msg": item("deep.png")}
    both = mailslit.openMsg(build(item("rgba.png", attachments=[inner])))

    def too_large(pixels):
        monkeypatch.setattr(mailslit._pdf._mailslit, "picture_allowance", lambda: (pixels, pixels))
        with warnings.catch_warnings(record=True) as seen:
            warnings.simplefilter("always")
            both.save(pdf=True, customPath=tmp_path)
        return [w.message.count for w in seen if w.category is mailslit.PictureTooLargeWarning]

    assert too_large(2 * 13 * 11) == []
    assert too_large(2 * 13 * 11 - 1) == [1]
    assert too_large(0) == [1, 1]
    monkeypatch.undo()
    assert both.getSavePdfBody() == both.getSavePdfBody()
