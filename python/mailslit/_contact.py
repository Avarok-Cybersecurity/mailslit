"""Contacts."""

from __future__ import annotations

import json
from functools import cached_property
from typing import Any

from ._contact_fields import AddressFields, MailFields, PersonFields
from ._message import MessageBase
from .enums import InsecureFeatures
from .exceptions import SecurityError

_MAIL = ("AddressType", "DisplayName", "EmailAddress", "OriginalDisplayName", "OriginalEntryId")
_FAX = ("AddressType", "EmailAddress", "Number", "OriginalDisplayName", "OriginalEntryId")
_KEYS = {
    "AddressType": "address_type",
    "DisplayName": "display_name",
    "EmailAddress": "email_address",
    "Number": "number",
    "OriginalDisplayName": "original_display_name",
    "OriginalEntryId": "original_entry_id",
}
_PHONES = {
    "Business": "businessTelephoneNumber",
    "Business 2": "businessTelephone2Number",
    "Assistant": "assistantTelephoneNumber",
    "Company Main Phone": "companyMainTelephoneNumber",
    "Home": "homeTelephoneNumber",
    "Home 2": "homeTelephone2Number",
    "Mobile": "mobileTelephoneNumber",
    "Car": "carTelephoneNumber",
    "Radio": "radioTelephoneNumber",
    "Pager": "pagerTelephoneNumber",
    "Callback": "callbackTelephoneNumber",
    "Other": "otherTelephoneNumber",
    "Primary Phone": "primaryTelephoneNumber",
    "Telex": "telexNumber",
    "TTY/TDD Phone": "tddTelephoneNumber",
    "ISDN": "isdnNumber",
    "Business Fax": "businessFaxNumber",
    "Home Fax": "homeFaxNumber",
}


def _joined(value):
    return ", ".join(value) if isinstance(value, list) else value


class Contact(PersonFields, AddressFields, MailFields, MessageBase):
    """A contact."""

    def _parts(self, start, names):
        values = {_KEYS[name]: getattr(self, start + name) for name in names}
        return values if any(value is not None for value in values.values()) else None

    @cached_property
    def email1(self) -> dict[str, Any] | None:
        return self._parts("email1", _MAIL)

    @cached_property
    def email2(self) -> dict[str, Any] | None:
        return self._parts("email2", _MAIL)

    @cached_property
    def email3(self) -> dict[str, Any] | None:
        return self._parts("email3", _MAIL)

    @property
    def emails(self) -> tuple[dict[str, Any] | None, ...]:
        return self.email1, self.email2, self.email3

    @cached_property
    def primaryFax(self) -> dict[str, Any] | None:
        return self._parts("primaryFax", _FAX)

    @cached_property
    def businessFax(self) -> dict[str, Any] | None:
        return self._parts("businessFax", _FAX)

    @cached_property
    def homeFax(self) -> dict[str, Any] | None:
        return self._parts("homeFax", _FAX)

    @property
    def faxNumbers(self) -> dict[str, dict[str, Any] | None]:
        return {"business": self.businessFax, "home": self.homeFax, "primary": self.primaryFax}

    @cached_property
    def contactPhoto(self) -> bytes | None:
        if not self.hasPicture:
            return None
        photos = (a.data for a in self.attachments if getattr(a, "isAttachmentContactPhoto", False))
        return next(photos, None)

    @property
    def businessCard(self) -> Any:
        """Not drawn by this package. ``businessCardDisplayDefinition`` tells how it looks."""
        if not self.insecureFeatures & InsecureFeatures.PIL_IMAGE_PARSING:
            return SecurityError(
                "PIL_IMAGE_PARSING must be enabled to create a business card image."
            )
        raise NotImplementedError("mailslit does not draw business cards.")

    def _day(self, date, local):
        """A day is shown when its local form is stored too, as Outlook always does."""
        if local is None:
            return None
        return (date or local).strftime(self.dateFormat)

    @property
    def headerFormatProperties(self) -> dict[str, dict[str, Any]]:
        emails: dict[str, Any] = {}
        for number, start in (("", "email1"), (" 2", "email2"), (" 3", "email3")):
            emails[f"Email{number}"] = getattr(self, f"{start}EmailAddress")
            emails[f"Email{number.strip()} Display As"] = getattr(self, f"{start}DisplayName")
        phones = {label: getattr(self, name) for label, name in _PHONES.items()}
        for label in ("Business 2", "Home 2"):
            phones[label] = _joined(phones[label])
        return {
            "-personal details-": {
                "Full Name": self.displayName,
                "Last Name": self.surname,
                "First Name": self.givenName,
                "Job Title": self.jobTitle,
                "Department": self.departmentName,
                "Company": self.companyName,
            },
            "-addresses-": {
                "Business Address": self.workAddress,
                "Home Address": self.homeAddress,
                "Other Address": self.otherAddress,
                "IM Address": self.instantMessagingAddress,
            },
            "-phone numbers-": phones,
            "-emails-": emails,
            "-other-": {
                "Birthday": self._day(self.birthday, self.birthdayLocal),
                "Anniversary": self._day(self.weddingAnniversary, self.weddingAnniversaryLocal),
                "Spouse/Partner": self.spouseName,
                "Profession": self.profession,
                "Children": _joined(self.childrensNames),
                "Hobbies": self.hobbies,
                "Assistant": self.assistant,
                "Web Page": self.webpageUrl,
            },
        }

    def getJson(self) -> str:
        return json.dumps(self.headerFormatProperties)
