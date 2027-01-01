"""Every case of the specification, against what extract-msg 0.60.2 gave for it."""

import collections

import pytest

from mailslit import _mailslit

from cases import load, replay
from conftest import in_berlin
from differences import MESSAGES, RTF

MSG, FRAGMENTS = load("msg-*.json"), load("rtf-*.json")


def raised(want):
    return isinstance(want, dict) and "error" in want


@in_berlin
@pytest.mark.parametrize("name", MSG)
def test_message(name):
    differences = [found for found in replay(MSG[name]) if not raised(found[1])]
    if name in MESSAGES:
        assert differences, f"no longer different: {MESSAGES[name]}"
    else:
        assert not differences


def unwrapped(rtf):
    found = _mailslit.rtf_unwrap(rtf.encode("latin-1"))
    return found and ("html" if found[0] else "text", found[1].decode("utf-8"))


def test_rtf():
    equal, different = 0, collections.Counter()
    for name, case in FRAGMENTS.items():
        # Cases without `out` raised, or gave bytes that are no UTF-8.
        if "out" not in case:
            continue
        try:
            same = unwrapped(case["rtf"]) == (case["type"], case["out"])
        except _exception():
            same = False
        group = name.rpartition("-")[0]
        equal += same
        different[group] += not same
    found = {group: count for group, count in different.items() if count}
    assert found.keys() == RTF.keys()
    # The numbers keep a change of behaviour from hiding among the differences that are meant.
    assert (equal, sum(found.values())) == EXPECTED, found


EXPECTED = (592, 274)


def _exception():
    from mailslit.exceptions import DeencapMalformedData

    return DeencapMalformedData


def test_cases_that_raised_raise_nothing_unknown():
    for case in FRAGMENTS.values():
        if "error" in case:
            try:
                unwrapped(case["rtf"])
            except _exception():
                pass
