"""The properties that items of every kind may have ([MS-OXCMSG] 2.2.1, [MS-OXPROPS])."""

from __future__ import annotations

from ._fields import COMMON, flag, member, number, structure, text, texts, time
from .enums import RetentionFlags, SideEffect
from .structures import ContactLinkEntry, ReportTag


class CommonFields:
    """Attributes that are a property each."""

    commonStart = time(COMMON, 0x8516)
    commonEnd = time(COMMON, 0x8517)
    contactLinkEntry = structure(COMMON, 0x8585, ContactLinkEntry)
    contacts = texts(COMMON, 0x853A)
    currentVersion = number(COMMON, 0x8552)
    currentVersionName = text(COMMON, 0x8554)
    reportTag = structure(0x0031, ReportTag)
    responseRequested = flag(0x0063)
    retentionDate = time(0x301C)
    retentionFlags = member(0x301D, RetentionFlags)
    sideEffects = member(COMMON, 0x8510, SideEffect)
