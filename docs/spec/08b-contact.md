# 08b: Contact (`IPM.Contact`)

Table notation: 08a, section 1. `Contact` derives from `MessageBase`; section 2 of 08a applies.
Cases: `items-properties-other-001`, `items-absent-007`, `items-other-001` to `-012`.

## 1. Plain attributes

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `account` | 3A00 001F | str |  |
| `addressBookProviderArrayType` | Addr:8029 0003 | enum `ElectronicAddressProperties` |  |
| `addressBookProviderEmailList` | Addr:8028 1003 | set of enum `ElectronicAddressProperties` |  |
| `assistant` | 3A30 001F | str |  |
| `assistantTelephoneNumber` | 3A2E 001F | str |  |
| `autoLog` | Addr:8025 000B | bool | `False` |
| `billing` | Com:8535 001F | str |  |
| `birthday` | 3A42 0040 | datetime |  |
| `birthdayEventEntryID` | Addr:804D 0102 | entry id |  |
| `birthdayLocal` | Addr:80DE 0040 | datetime |  |
| `businessCardCardPicture` | Addr:8041 0102 | bytes |  |
| `businessCardDisplayDefinition` | Addr:8040 0102 | `BusinessCardDisplayDefinition` |  |
| `businessHomePage` | 3A51 001F | str |  |
| `businessTelephone2Number` | 3A1B 001F or 3A1B 101F | list of str | `[]` |
| `businessTelephoneNumber` | 3A08 001F | str |  |
| `callbackTelephoneNumber` | 3A02 001F | str |  |
| `carTelephoneNumber` | 3A1E 001F | str |  |
| `childrensNames` | 3A58 101F | list of str | `[]` |
| `companyMainTelephoneNumber` | 3A57 001F | str |  |
| `companyName` | 3A16 001F | str |  |
| `computerNetworkName` | 3A49 001F | str |  |
| `contactCharacterSet` | Addr:8023 0003 | int |  |
| `contactItemData` | Addr:8007 1003 | tuple of int |  |
| `contactLinkGlobalAddressListLinkID` | Addr:80E8 0048 | str, `{8-4-4-4-12}` in capitals |  |
| `contactLinkGlobalAddressListLinkState` | Addr:80E6 0003 | enum `ContactLinkState` |  |
| `contactLinkLinkRejectHistory` | Addr:80E5 1102 | list of bytes |  |
| `contactLinkSMTPAddressCache` | Addr:80E3 101F | list of str |  |
| `contactLinkedGlobalAddressListEntryID` | Addr:80E2 0102 | entry id |  |
| `contactUserField1` | Addr:804F 001F | str |  |
| `contactUserField2` | Addr:8050 001F | str |  |
| `contactUserField3` | Addr:8051 001F | str |  |
| `contactUserField4` | Addr:8052 001F | str |  |
| `customerID` | 3A4A 001F | str |  |
| `departmentName` | 3A18 001F | str |  |
| `displayName` | 3001 001F | str |  |
| `displayNamePrefix` | 3A45 001F | str |  |
| `fileUnder` | Addr:8005 001F | str |  |
| `fileUnderID` | Addr:8006 0003 | int |  |
| `freeBusyLocation` | Addr:80D8 001F | str |  |
| `ftpSite` | 3A4C 001F | str |  |
| `gender` | 3A4D 0002 | enum `Gender` | `Gender.UNSPECIFIED` |
| `generation` | 3A05 001F | str |  |
| `givenName` | 3A06 001F | str |  |
| `governmentIDNumber` | 3A07 001F | str |  |
| `hasPicture` | Addr:8015 000B | bool | `False` |
| `hobbies` | 3A43 001F | str |  |
| `homeTelephone2Number` | 3A2F 001F or 3A2F 101F | list of str | `[]` |
| `homeTelephoneNumber` | 3A09 001F | str |  |
| `initials` | 3A0A 001F | str |  |
| `instantMessagingAddress` | Addr:8062 001F | str |  |
| `isContactLinked` | Addr:80E0 000B | bool | `False` |
| `isdnNumber` | 3A2D 001F | str |  |
| `jobTitle` | 3A17 001F | str |  |
| `language` | 3A0C 001F | str |  |
| `lastModifiedBy` | 3FFA 001F | str |  |
| `location` | 3A0D 001F | str |  |
| `managerName` | 3A4E 001F | str |  |
| `middleName` | 3A44 001F | str |  |
| `mobileTelephoneNumber` | 3A1C 001F | str |  |
| `nickname` | 3A4F 001F | str |  |
| `officeLocation` | 3A19 001F | str |  |
| `organizationalIDNumber` | 3A10 001F | str |  |
| `oscSyncEnabled` | 7C24 000B | bool | `False` |
| `otherTelephoneNumber` | 3A1F 001F | str |  |
| `pagerTelephoneNumber` | 3A21 001F | str |  |
| `personalHomePage` | 3A50 001F | str |  |
| `phoneticCompanyName` | Addr:802E 001F | str |  |
| `phoneticGivenName` | Addr:802C 001F | str |  |
| `phoneticSurname` | Addr:802D 001F | str |  |
| `postalAddressID` | Addr:8022 0003 | enum `PostalAddressID` | `PostalAddressID.UNSPECIFIED` |
| `primaryTelephoneNumber` | 3A1A 001F | str |  |
| `profession` | 3A46 001F | str |  |
| `radioTelephoneNumber` | 3A1D 001F | str |  |
| `referenceEntryID` | Com:85BD 0102 | entry id |  |
| `referredByName` | 3A47 001F | str |  |
| `spouseName` | 3A48 001F | str |  |
| `surname` | 3A11 001F | str |  |
| `tddTelephoneNumber` | 3A4B 001F | str |  |
| `telexNumber` | 3A2C 001F | str | `[]` |
| `userX509Certificate` |  | always `None`: 3A70 1102 is not read |  |
| `webpageUrl` | Addr:802B 001F | str |  |
| `weddingAnniversary` | 3A41 0040 | datetime |  |
| `weddingAnniversaryEventEntryID` | Addr:804E 0102 | entry id |  |
| `weddingAnniversaryLocal` | Addr:80DF 0040 | datetime |  |

`businessTelephone2Number`, `homeTelephone2Number` and `telexNumber` give a str when the 001F form exists, a list when only the 101F form does.

## 2. Addresses

| Part | `homeAddress…` | `workAddress…` | `otherAddress…` | `mailAddress…` |
|---|---|---|---|---|
| (whole) | Addr:801A | Addr:801B | Addr:801C | 3A15 |
| `Street` | 3A5D | Addr:8045 | 3A63 | 3A29 |
| `Locality` | 3A59 | Addr:8046 | 3A5F | 3A27 |
| `StateOrProvince` | 3A5C | Addr:8047 | 3A62 | 3A28 |
| `PostalCode` | 3A5B | Addr:8048 | 3A61 | 3A2A |
| `Country` | 3A5A | Addr:8049 | 3A60 | 3A26 |
| `PostOfficeBox` | 3A5E | Addr:804A | 3A64 | 3A2B |
| `CountryCode` | Addr:80DA | Addr:80DB | Addr:80DC | Addr:80DD |

All are strings (001F), `None` when absent. The whole address is not built from its parts.

## 3. Mail and fax addresses

| Part | `email1…` / `2` / `3` | `primaryFax…` | `businessFax…` | `homeFax…` |
|---|---|---|---|---|
| `DisplayName` | Addr:8080 / 8090 / 80A0 | | | |
| `AddressType` | Addr:8082 / 8092 / 80A2 | Addr:80B2 | Addr:80C2 | Addr:80D2 |
| `EmailAddress` | Addr:8083 / 8093 / 80A3 | Addr:80B3 | Addr:80C3 | Addr:80D3 |
| `OriginalDisplayName` | Addr:8084 / 8094 / 80A4 | Addr:80B4 | Addr:80C4 | Addr:80D4 |
| `OriginalEntryId` (0102, entry id) | Addr:8085 / 8095 / 80A5 | Addr:80B5 | Addr:80C5 | Addr:80D5 |
| `Number` | | 3A23 | 3A24 | 3A25 |

- `email1`, `email2`, `email3`, `primaryFax`, `businessFax`, `homeFax` are dicts, or `None` when every part is absent. Keys, in
  order: mail `address_type`, `display_name`, `email_address`, `original_display_name`, `original_entry_id`; fax `address_type`,
  `email_address`, `number`, `original_display_name`, `original_entry_id`. Missing parts are `None`.
- `emails` is the tuple of the three mail dicts, each possibly `None`.
- `faxNumbers` is a dict with the keys `business`, `home`, `primary`, in this order; the values are the dicts above or `None`.

## 4. Picture and card

- `contactPhoto`: the data of the first attachment whose 7FFF 000B (`isAttachmentContactPhoto`) is true; neither the usual file
  name `ContactPicture.jpg` nor `hasPicture` matters. `None` otherwise (`items-other-010` to `-012`).
- `businessCard` draws the card as an image. Without the insecure feature `PIL_IMAGE_PARSING` the attribute's value **is** (it is
  returned, not raised) a `SecurityError("PIL_IMAGE_PARSING must be enabled to create a business card image.")`. With the feature
  and without Pillow: `ImportError("PIL or Pillow is required for generating the business card.")`. The drawing itself is not described.

## 5. Header lines and `getJson()`

| Group | Label = attribute |
|---|---|
| `-personal details-` | `Full Name` displayName, `Last Name` surname, `First Name` givenName, `Job Title` jobTitle, `Department` departmentName, `Company` companyName |
| `-addresses-` | `Business Address` workAddress, `Home Address` homeAddress, `Other Address` otherAddress, `IM Address` instantMessagingAddress |
| `-phone numbers-` | `Business` businessTelephoneNumber, `Business 2` businessTelephone2Number, `Assistant` assistantTelephoneNumber, `Company Main Phone` companyMainTelephoneNumber, `Home` homeTelephoneNumber, `Home 2` homeTelephone2Number, `Mobile` mobileTelephoneNumber, `Car` carTelephoneNumber, `Radio` radioTelephoneNumber, `Pager` pagerTelephoneNumber, `Callback` callbackTelephoneNumber, `Other` otherTelephoneNumber, `Primary Phone` primaryTelephoneNumber, `Telex` telexNumber, `TTY/TDD Phone` tddTelephoneNumber, `ISDN` isdnNumber, `Business Fax` businessFaxNumber, `Home Fax` homeFaxNumber |
| `-emails-` | `Email` email1EmailAddress, `Email Display As` email1DisplayName, `Email 2` email2EmailAddress, `Email2 Display As` email2DisplayName, `Email 3` email3EmailAddress, `Email3 Display As` email3DisplayName |
| `-other-` | `Birthday` birthday, `Anniversary` weddingAnniversary, `Spouse/Partner` spouseName, `Profession` profession, `Children` childrensNames, `Hobbies` hobbies, `Assistant` assistant, `Web Page` webpageUrl |

- There is no `Importance` line and the subject is not printed.
- `Business 2`, `Home 2` and `Children` join a list with `, `; no value gives an empty string and no line.
- `Telex` is the raw value: a str as it is, a list printed in Python form (`['1', '2']`), no value an empty list and no line.
- The two dates are written by `dateFormat` (default `%d %B, %Y`) from 3A42 and 3A41, but only when the **local** property 80DE
  or 80DF exists as well; without it there is no line. When only the local one exists, `headerFormatProperties`, `getJson()` and
  saving raise `TypeError("unsupported format string passed to NoneType.__format__")` (`items-other-005` to `-007`).
- `getJson()` is this dict itself, groups and labels as keys, without `body`.
- A contact with no value at all: `getSaveBody()` raises `IndexError("list index out of range")`; so does a post without values (08c).
