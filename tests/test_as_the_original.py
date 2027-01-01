"""Details that were found by comparing every saved file of the public mails."""

import uuid

import pytest

import mailslit
from mailslit import msg_classes
from mailslit.structures.entry_id import OneOffRecipient

from cases import build

NOTE = [["001A001F", "IPM.Note"], ["340D0003", 262144], ["1000001F", "b"]]
ONE_OFF = "AAAAAIErH6S+oxAZnW4A3QEPVAIAAAGQQQBuAG4AAABTAE0AVABQAAAAYQBuAG4AQAB4AC4AbwByAGcAAAA="


def message(*props, **more):
    return mailslit.openMsg(build({"props": [*NOTE, *props], **more}))


@pytest.mark.parametrize(
    ("subject", "line"),
    [
        ("it's", "it&#x27;s"),
        ("a  b", "a&nbsp;&nbsp;b"),
        (" a b ", " a b "),
        ("a\n   b", "a<br/>&nbsp;&nbsp;&nbsp;b"),
    ],
)
def test_signs_and_spaces_of_the_header_block(subject, line):
    assert (
        f"<b>Subject:</b>&nbsp;{line}<o:p>" in message(["0037001F", subject]).htmlInjectableHeader
    )


@pytest.mark.parametrize(
    ("html", "prepared"),
    [
        ('<p class=" a  b " id=" a  b ">x</p>', '<p class="a b" id=" a  b ">x</p>'),
        ('<p class="a" class="b">x</p>', '<p class="b">x</p>'),
        ("<![if !vml]>x<![endif]>", "<?if !vml?>x<?endif?>"),
        ('<a rel="a  b" rev="">x</a>', '<a rel="a b" rev="">x</a>'),
    ],
)
def test_the_one_form_of_prepared_html(html, prepared):
    item = message(["10130102", {"text": f"<html><body>{html}</body></html>"}])
    assert prepared in item.htmlBodyPrepared.decode()


def test_a_subject_that_is_only_a_zero_gives_a_short_folder_name():
    assert message(["0037001F", "\0"]).defaultFolderName == "00-00-00_0000"
    assert message().defaultFolderName == "00-00-00_0000 [No subject]"


def test_the_address_of_a_recipient_is_an_object():
    props = [["3001001F", "Ann"], ["0FFF0102", {"b64": ONE_OFF}]]
    found = message(recipients=[{"props": props}]).recipients[0].entryID
    assert isinstance(found, OneOffRecipient)
    assert (found.displayName, found.emailAddress) == ("Ann", "ann@x.org")
    assert message(recipients=[{"props": props[:1]}]).recipients[0].entryID is None


def test_an_attached_file_has_no_class():
    file = {"props": [["37050003", 1], ["37010102", {"text": "x"}]]}
    assert uuid.UUID(message(attachments=[file]).attachments[0].clsid).int == 0


def test_an_exception_of_a_series_is_related_to_a_meeting():
    assert issubclass(msg_classes.MeetingException, msg_classes.MeetingRelated)
    assert not issubclass(msg_classes.MeetingException, msg_classes.Calendar)


def test_the_own_function_for_html_can_be_read():
    def own(rtf, kind):
        return b""

    data = build({"props": NOTE})
    assert mailslit.openMsg(data, deencapsulationFunc=own).deencapsulationFunc is own
    assert mailslit.openMsg(data).deencapsulationFunc is None
