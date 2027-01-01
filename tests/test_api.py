"""Ways to open a file, and the calls that the recorded cases do not make."""

import io
import pathlib
import shutil

import pytest

import mailslit
from mailslit.exceptions import InvalidFileFormatError, InvalidPropertyIdError

from cases import ROOT
from mkmsg import build

FULL = ROOT / "crates" / "mailslit" / "tests" / "data" / "full.msg"


def test_everything_that_can_be_opened():
    raw = FULL.read_bytes()
    assert mailslit.openMsg(str(FULL)).filename == str(FULL)
    for source in (FULL, raw, io.BytesIO(raw)):
        assert mailslit.openMsg(source).subject == "Re: caf\u00e9"
        assert mailslit.Message(source).subject == "Re: caf\u00e9"
    for nothing in (None, "", b""):
        with pytest.raises(ValueError, match="must be set"):
            mailslit.openMsg(nothing)
    with pytest.raises(TypeError):
        mailslit.openMsg(bytearray(raw))
    with pytest.raises(FileNotFoundError):
        mailslit.openMsg("no-such-file.msg")
    with pytest.raises(InvalidFileFormatError):
        mailslit.openMsg(b"x" * 2000)


def test_several_at_once(tmp_path):
    for name in ("a.msg", "b.msg"):
        shutil.copy(FULL, tmp_path / name)
    assert len(mailslit.openMsgBulk(str(tmp_path / "*.msg"))) == 2
    (tmp_path / "c.msg").write_bytes(b"x" * 2000)
    error, path = mailslit.openMsgBulk(tmp_path / "*.msg")
    assert isinstance(error, InvalidFileFormatError)
    assert pathlib.Path(path).name == "c.msg"


def test_what_was_read_stays_after_close():
    with mailslit.openMsg(FULL) as msg:
        assert msg.sender == "Zoe <zoe@example.org>"
    assert msg.sender == "Zoe <zoe@example.org>"
    msg.close()
    with pytest.raises(OSError, match="closed"):
        msg.inReplyTo  # noqa: B018


def test_streams_by_name():
    msg = mailslit.openMsg(FULL)
    inner = msg.attachments[1].data
    assert msg.getStringStream("__substg1.0_0037") == "Re: caf\u00e9"
    assert msg.getStream("__SUBSTG1.0_0037001f") == "Re: caf\u00e9".encode("utf-16-le")
    assert inner.getStringStream("__substg1.0_0037") == "the inner one"
    assert inner.getStringStream("__substg1.0_0037", prefix=False) == "Re: caf\u00e9"
    assert msg.getStream("nothing") is None
    assert msg.exists("__recip_version1.0_#00000000/__substg1.0_3001001F")
    assert msg.sExists("__recip_version1.0_#00000000/__substg1.0_3001")
    assert not msg.sExists("__recip_version1.0_#00000009/__substg1.0_3001")
    assert msg.existsTypedProperty("0037") == (True, 1)
    assert "__substg1.0_0037001F" in msg.slistDir()
    assert str(inner.prefix) == "__attach_version1.0_#00000001/__substg1.0_3701000D"


def test_properties():
    msg = mailslit.openMsg(FULL)
    assert msg.getPropertyVal("0E07") == msg.getPropertyVal(0x0E070003) == 1
    assert msg.getPropertyVal("0001", 7) == 7
    with pytest.raises(InvalidPropertyIdError):
        msg.getPropertyVal("zz")
    with pytest.raises(ValueError, match="not the number"):
        msg.getPropertyVal("00370")
    assert msg.props["340D0003"].value == 262144
    assert msg.props.recipientCount == 2
    guid = "{00020386-0000-0000-C000-000000000046}"
    assert msg.getNamedProp("X-SPAM", guid) == "no"
    assert msg.namedProperties[("8554", "{00062008-0000-0000-c000-000000000046}")] == "16.0"


def test_numbers_in_named_properties_of_several_values():
    guid = "{00062004-0000-0000-C000-000000000046}"
    recipe = {
        "props": [["001A001F", "IPM.Contact"], ["340D0003", 262144]],
        "named": [{"guid": guid, "id": 0x8028, "type": "1003", "value": [0, 3]}],
    }
    assert mailslit.openMsg(build(recipe)).getNamedProp("8028", guid) == [0, 3]
