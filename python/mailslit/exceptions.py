"""The exceptions, with the names and the hierarchy of extract-msg."""


class ExMsgBaseException(Exception):
    """The base of all of them."""


class DeencapMalformedData(ExMsgBaseException):
    """RTF, compressed or not, that cannot be read."""


class FeatureNotImplemented(ExMsgBaseException):
    """Something that this package does not do."""


class InvalidFileFormatError(ExMsgBaseException):
    """Not a .msg file, or a damaged one."""


class InvalidPropertyIdError(ExMsgBaseException, ValueError):
    """A property name that is none."""


class LimitExceededError(InvalidFileFormatError):
    """More of something than this package reads; extract-msg has no such limits."""


class StandardViolationError(InvalidFileFormatError):
    """A file without something that the format requires."""


class UnknownCodepageError(ExMsgBaseException):
    """Texts in a code page that does not exist."""


class UnknownTypeError(ExMsgBaseException):
    """A type of property that does not exist."""


class UnrecognizedMSGTypeError(ExMsgBaseException):
    """An Outlook item of an unknown class."""


class UnsupportedEncodingError(FeatureNotImplemented):
    """Texts in a code page that Python has no codec for."""


class UnsupportedMSGTypeError(FeatureNotImplemented):
    """An Outlook item that is known and not supported."""
