"""Objects of other programs as attachments: what differs from extract-msg, and own handlers."""

import base64
import io
import pathlib

import pytest

import mailslit
from mailslit.attachments import custom_att_handler as handlers
from mailslit.enums import AttachmentType, ErrorBehavior, InsecureFeatures, ODTCf, ODTPersist1

from mkmsg import build

DIB = "00000316-0000-0000-C000-000000000046"
SIZE = (2540).to_bytes(4, "little") + (1270).to_bytes(4, "little")


def mail(streams, clsid=DIB, name="l", **options):
    named = [["3707001F", name]] if name else []
    storage = {"clsid": clsid, "streams": {key: {"b64": value} for key, value in streams.items()}}
    attachment = {"props": [["37050003", 6], *named], "storage": storage}
    recipe = {"props": [["001A001F", "IPM.Note"]], "attachments": [attachment]}
    return mailslit.openMsg(build(recipe), **options)


def coded(data):
    return base64.b64encode(data).decode()


def test_a_picture_without_a_name_is_saved(tmp_path):
    attachment = mail({"CONTENTS": coded(b"BM")}, name=None).attachments[0]
    _, path = attachment.save(customPath=tmp_path)
    assert path.endswith(".bmp") and pathlib.Path(path).read_bytes() == b"BM"


def test_what_programs_wrote_beside_an_object():
    streams = {
        "CONTENTS": coded(b"q"),
        "\x02OlePres000": coded(b"first"),
        "\x02OlePres001": coded(b"second"),
        "\x03ObjInfo": coded(bytes([0x10, 0, 5, 0, 1, 0])),
        "\x01Ole": coded(bytes([1, 0, 0, 2, 1, 0, 0, 0]) + bytes(12) + b"places of the source"),
    }
    handler = mail(streams).attachments[0].customHandler
    assert list(handler.presentationObjs.values()) == [b"first", b"second"]
    info = handler.objInfo
    assert (info.odtPersist1, info.cf) == (ODTPersist1.F_LINK, ODTCf.DEVICE_INDEPENDENT_BITMAP)
    assert (info.odtPersist2, info.toBytes()) == (1, bytes([0x10, 0, 5, 0, 1, 0]))
    assert handler.ole.flags == 1


def test_a_picture_as_rtf():
    image = pytest.importorskip("PIL.Image")
    out = io.BytesIO()
    image.new("RGB", (2, 3), "red").save(out, "BMP")
    place = bytes([1, 0, 0, 0]) + SIZE
    streams = {"CONTENTS": coded(out.getvalue()), "\x03MailStream": coded(place)}
    msg = mail(streams, insecureFeatures=InsecureFeatures.PIL_IMAGE_PARSING)
    rtf = msg.attachments[0].customHandler.generateRtf()
    assert rtf.startswith(b"{\\*\\shppict\n{\\pict\\picscalex100\\picscaley100\\picw2\\pich3")
    assert b"\\picwgoal1440\\pichgoal720\n\\pngblip 89504e47" in rtf and rtf.endswith(b"}}")


@pytest.fixture
def registered(monkeypatch):
    monkeypatch.setattr(handlers, "_handlers", list(handlers._handlers))

    class Own(handlers.CustomAttachmentHandler):
        data, obj, name = b"own", 1, "own.txt"

        def __init__(self, attachment):
            super().__init__(attachment)
            if self.getStream("bad"):
                raise KeyError("bad")

        @staticmethod
        def isCorrectHandler(attachment):
            return attachment.clsid.startswith("0000ABCD")

        def generateRtf(self):
            return None

    handlers.registerHandler(Own)
    return Own


def test_own_handlers(registered, tmp_path):
    clsid = "0000ABCD" + DIB[8:]
    attachment = mail({"x": coded(b"y")}, clsid).attachments[0]
    assert isinstance(attachment.customHandler, registered)
    assert attachment.customHandler.getStreamAs("x", bytes.decode) == "y"
    assert attachment.save(customPath=tmp_path)[1].endswith("own.txt")
    with pytest.raises(KeyError):
        mail({"bad": coded(b"y")}, clsid)
    broken = mail({"bad": coded(b"y")}, clsid, errorBehavior=ErrorBehavior.ATTACH_BROKEN)
    assert broken.attachments[0].type is AttachmentType.BROKEN
    # Those of this package come first.
    first = mail({"CONTENTS": coded(b"y")}).attachments[0].customHandler
    assert isinstance(first, handlers.OutlookImageDIB)


@pytest.mark.parametrize("wrong", [1, int])
def test_what_is_no_handler(wrong):
    with pytest.raises(ValueError, match="must be a"):
        handlers.registerHandler(wrong)
