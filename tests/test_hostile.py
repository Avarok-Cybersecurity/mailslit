"""Damaged files, and mails that somebody wrote to do harm: our exceptions, and nothing else."""

import random
import sys
import time

import pytest

import mailslit
from mailslit.exceptions import ExMsgBaseException, LimitExceededError

from cases import ROOT
from mkmsg import build

FIXTURES = sorted((ROOT / "crates" / "mailslit" / "tests" / "data").glob("*.msg"))
ATTRIBUTES = (
    "subject", "sender", "to", "cc", "bcc", "date", "receivedTime", "parsedDate", "messageId",
    "inReplyTo", "header", "headerDict", "importance", "sensitivity", "priority", "body",
    "htmlBody", "rtfBody", "detectedBodies", "classified", "recipients", "attachments",
)  # fmt: skip


def expect(call, *arguments):
    """The result, or None when the file is refused in one of the ways that are documented."""
    try:
        return call(*arguments)
    except (ExMsgBaseException, NotImplementedError):
        return None
    except ValueError as error:  # A number that an enumeration does not have, as in extract-msg.
        assert "is not a valid" in str(error)
        return None


def read(item):
    for name in ATTRIBUTES:
        expect(getattr, item, name, None)
    for attachment in expect(getattr, item, "attachments") or ():
        inner = expect(getattr, attachment, "data")
        if hasattr(inner, "classType"):
            read(inner)
    for _, prop in item.props.items():
        getattr(prop, "value", None)
    for name in expect(getattr, item, "named") or ():
        expect(item.getNamedProp, *name)


def try_to_read(data):
    item = expect(lambda: mailslit.openMsg(data, strict=False))
    if item is not None:
        read(item)
    return item is not None


@pytest.mark.parametrize("path", FIXTURES, ids=lambda path: path.stem)
def test_damage_gives_our_exceptions(path):
    original, numbers, opened = path.read_bytes(), random.Random(1), 0
    for _ in range(1500):
        data = bytearray(original)
        for _ in range(numbers.randint(1, 8)):
            data[numbers.randrange(512, len(data))] = numbers.randrange(256)
        opened += try_to_read(bytes(data))
    assert opened > 300, "the damage has to leave files that open"


def signed(mail):
    return build(
        {
            "props": [["001A001F", "IPM.Note.SMIME.MultipartSigned"], ["340D0003", 262144]],
            "attachments": [{"props": [["37050003", 1], ["37010102", {"text": mail}]]}],
        }
    )


def test_parts_inside_parts_of_a_signed_mail():
    depth = sys.getrecursionlimit() * 3
    boundaries = range(depth)
    mail = "".join(
        f'Content-Type: multipart/mixed; boundary="b{i}"\n\n--b{i}\n' for i in boundaries
    )
    with pytest.raises(LimitExceededError):
        mailslit.openMsg(signed(mail))


def test_a_header_that_repeats_itself():
    for piece in ("=?utf-8?Q?a?= ", "=?", "From: a\r\n", "a: =?x?B?", "\r\n "):
        text = piece * (1_000_000 // len(piece))
        data = build(
            {"props": [["001A001F", "IPM.Note"], ["340D0003", 1 << 18], ["007D001F", text]]}
        )
        started = time.perf_counter()
        item = mailslit.openMsg(data)
        item.sender, item.to, item.messageId  # noqa: B018
        assert time.perf_counter() - started < 20, piece


def test_messages_inside_messages_have_a_limit():
    recipe = {"props": [["001A001F", "IPM.Note"], ["340D0003", 262144]]}
    for _ in range(70):
        recipe = {
            "props": recipe["props"],
            "attachments": [{"props": [["37050003", 5]], "msg": recipe}],
        }
    with pytest.raises(LimitExceededError):
        mailslit.openMsg(build(recipe))


def test_names_are_given_and_never_used():
    item = mailslit.openMsg(FIXTURES[1].read_bytes())
    assert item.attachments[0].longFilename == "../../etc/passwd"
    for call in (item.save, item.attachments[0].save, item.saveAttachments, item.saveRaw):
        with pytest.raises(NotImplementedError):
            call()


def test_dates_out_of_range_stay_numbers():
    props = [["001A001F", "IPM.Note"], ["340D0003", 262144]]
    for number in (float("inf"), float("nan"), 1e300):
        item = mailslit.openMsg(build({"props": [*props, ["60010007", number]]}))
        assert repr(item.getPropertyVal("60010007")) == repr(number)
    for ticks in (0, 2**63, 2**64 - 1):
        item = mailslit.openMsg(build({"props": [*props, ["60020040", ticks]]}))
        assert item.getPropertyVal("60020040").year in (1601, 9999)
