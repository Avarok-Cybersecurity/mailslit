"""The exceptions, with the names and the hierarchy of extract-msg."""


class ExMsgBaseException(Exception):
    """The base of all of them."""


class ConversionError(ExMsgBaseException):
    """Something that could not be turned into another format."""


class DataNotFoundError(ExMsgBaseException):
    """A body was asked for that the message does not have."""


class DeencapMalformedData(ExMsgBaseException):
    """RTF, compressed or not, that cannot be read."""


class DependencyError(ExMsgBaseException):
    """Pillow is missing, which only ``generateRtf()`` of a picture needs."""


class FeatureNotImplemented(ExMsgBaseException):
    """Something that this package does not do."""


class IncompatibleOptionsError(ExMsgBaseException):
    """Options that exclude each other."""


class InvalidFileFormatError(ExMsgBaseException):
    """Not a .msg file, or a damaged one."""


class InvalidPropertyIdError(ExMsgBaseException, ValueError):
    """A property name that is none."""


class LimitExceededError(InvalidFileFormatError):
    """More of something than this package reads; extract-msg has no such limits."""


class MimetypeFailureError(ExMsgBaseException):
    """A picture whose type is not known."""


class SecurityError(ExMsgBaseException):
    """Something that has to be allowed first."""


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


# The following exist so that programs can name them. Nothing in this package raises them: it starts
# no other program, needs no other package, and has no such limits.


class DeencapNotEncapsulated(ExMsgBaseException):
    """Never raised here."""


class NotWritableError(ExMsgBaseException):
    """Never raised here."""


class PrefixError(ExMsgBaseException):
    """Never raised here."""


class TZError(ExMsgBaseException):
    """Never raised here."""


class TooManySectorsError(ExMsgBaseException):
    """Never raised here."""


class ExecutableNotFound(DependencyError):
    """Never raised here."""


class WKError(DependencyError):
    """Never raised here."""
