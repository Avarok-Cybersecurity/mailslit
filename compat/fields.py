"""Every public property of an item, whatever its class is called and has."""

import datetime
import enum

#: What is not a value of the message, or is compared in another way.
ELSEWHERE = {
    "attachments", "data", "dataType", "policy", "recipients", "named", "namedProperties",
    "props", "path", "filename",
    "parentMsg", "treePath", "msg", "headerInit", "attachmentsDelayed", "attachmentsReady",
    "initAttachmentFunc", "errorBehavior", "insecureFeatures", "recipientSeparator", "dateFormat",
    "datetimeFormat", "deencapsulatedRtf", "header", "recipientTypeClass", "kwargs", "prefix",
    "randomFilename", "signedAttachmentClass", "dir",
}  # fmt: skip


def names(item):
    """The names of the properties of an object, those of its parents included."""
    found = set()
    for kind in type(item).__mro__:
        for name, value in vars(kind).items():
            is_method = callable(value) or isinstance(value, (staticmethod, classmethod))
            if not is_method and name[0] != "_":
                found.add(name)
    found |= {name for name in getattr(item, "__dict__", ()) if name[0] != "_"}
    return sorted(found - ELSEWHERE)


def values(item, plain, depth=4):
    """Name and value of every property. Objects with properties of their own become mappings."""
    found = {"class": type(item).__name__}
    for name in names(item):
        try:
            found[name] = value_of(getattr(item, name), plain, depth)
        except Exception as error:
            found[name] = {"error": type(error).__name__}
    return found


def value_of(value, plain, depth):
    if isinstance(value, (list, tuple)):
        return [value_of(inner, plain, depth) for inner in value]
    if isinstance(value, (datetime.date, enum.Enum, type, set)):
        return plain(value)
    if isinstance(value, dict):
        return {str(key): value_of(inner, plain, depth) for key, inner in value.items()}
    if isinstance(value, (bytes, str, int, float)) or value is None or not depth:
        return plain(value)
    return values(value, plain, depth - 1) if names(value) else plain(value)
