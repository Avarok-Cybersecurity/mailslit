"""Where saved files go: a folder on the disk, or a place in a zip archive.

The names come from whoever sent the message. None of them can lead out of
the folder that the caller chose.
"""

from __future__ import annotations

import os

_FORBIDDEN = '\\/:*?"<>|'
_REMOVED = str.maketrans("", "", _FORBIDDEN + "\0")
#: Names that Windows gives to devices, with any extension.
_DEVICES = {"CON", "PRN", "AUX", "NUL", *(f"{d}{n}" for d in ("COM", "LPT") for n in range(1, 10))}
_CONTROLS = str.maketrans("", "", "".join(map(chr, range(32))))
_MOST_COPIES = 100
_LONGEST_BYTES = 255
#: What is longer is no extension.
_LONGEST_ENDING = 64


def checked(name):
    """A name that the caller chose; nothing is removed from it without a word."""
    if any(character in name for character in _FORBIDDEN):
        raise ValueError(
            "Invalid character found in customFilename. Must not contain any of the following "
            r'characters: \/:*?"<>|'
        )
    return name


def cleaned(name):
    return name.translate(_REMOVED).strip()


def windows_name(name):
    """The name as Windows can keep it: no controls, no dot or space at the end, and no device."""
    name = name.translate(_CONTROLS).rstrip(". ") or "_"
    return f"_{name}" if name.partition(".")[0].rstrip().upper() in _DEVICES else name


def _possible(name):
    return windows_name(name) if os.name == "nt" else name


def _split(name):
    """The name without its extension, and the extension."""
    stem, ending = os.path.splitext(name)
    return (name, "") if len(os.fsencode(ending)) > _LONGEST_ENDING else (stem, ending)


def _fits(stem, ending, number):
    """The name with its number, in no more bytes than file systems take."""
    ending = f" ({number}){ending}" if number > 1 else ending
    room = _LONGEST_BYTES - len(os.fsencode(ending))
    raw = stem.encode("utf-8", "surrogatepass")
    return stem + ending if len(raw) <= room else raw[:room].decode("utf-8", "ignore") + ending


def _names(name):
    """The name, and what to try when it is taken. ``.`` and ``..`` are never free."""
    name = _possible(name)
    stem, ending = _split(name)
    first = 2 if name.strip(".") == "" and len(name) < 3 else 1
    return (_fits(stem, ending, number) for number in range(first, _MOST_COPIES))


def shortened(name, longest):
    """Cuts a file name and keeps its extension."""
    if len(name) <= longest:
        return name
    stem, ending = _split(name)
    return stem[: longest - len(ending)] + ending


class Folder:
    """A folder on the disk."""

    def __init__(self, path, allowance) -> None:
        from pathlib import Path

        self.allowance = allowance
        self.path = Path(path)
        self.reserved: set[str] = set()

    def inner(self, name):
        """A new folder in this one."""
        name = _possible(name)
        for free in (f"{name} ({n})" if n > 1 else name for n in range(1, _MOST_COPIES)):
            try:
                target = self.path / free
                if free in ("", ".", ".."):
                    continue
                self.path.mkdir(parents=True, exist_ok=True)
                target.mkdir()
            except FileExistsError as error:
                reason = error
            except OSError as error:
                reason = error
                break
            else:
                return Folder(target, self.allowance)
        raise OSError(f'Failed to create directory "{self.path / name}". Reason: {reason}')

    def add(self, name, data, overwrite=False):
        """Writes a file under this name, or under one with a number if it is taken."""
        for free in _names(name):
            if free.casefold() in self.reserved:
                continue
            try:
                # Without `overwrite` an existing file is never followed or changed, a link neither.
                with open(self.path / free, "wb" if overwrite else "xb") as file:
                    file.write(data)
            except FileExistsError:
                continue
            return str(self.path / free)
        raise FileExistsError(
            f'Could not create the specified file because it already exists ("{self.path / name}").'
        )

    def put(self, name, data):
        """Writes a file under exactly this name."""
        (self.path / name).write_bytes(data)
        return str(self.path / name)


class _Archive:
    """An open archive, and the names in it."""

    def __init__(self, file) -> None:
        self.file = file
        self.names: set[str] = set()
        for name in file.namelist():
            self.note(name)

    def note(self, name):
        while name and name not in self.names:
            self.names.add(name)
            name = name.rpartition("/")[0]


class Place:
    """A folder in an archive. Nothing is written for the folder itself."""

    def __init__(self, archive, path, allowance) -> None:
        self.allowance = allowance
        self.archive = archive
        self.path = path
        self.reserved: set[str] = set()

    def _join(self, name):
        return (self.path / name).as_posix()

    def inner(self, name):
        for free in (f"{name} ({n})" if n > 1 else name for n in range(1, _MOST_COPIES)):
            if free not in ("", ".", "..") and self._join(free) not in self.archive.names:
                return Place(self.archive, self.path / free, self.allowance)
        raise OSError(f'Failed to create directory "{self._join(name)}". Reason: it exists')

    def add(self, name, data, overwrite=False):
        for free in _names(name):
            taken = not overwrite and self._join(free) in self.archive.names
            if not taken and free.casefold() not in self.reserved:
                return self.put(free, data)
        raise FileExistsError(
            f'Could not create the specified file because it already exists ("{self._join(name)}").'
        )

    def put(self, name, data):
        path = self._join(name)
        self.archive.file.writestr(path, data)
        self.archive.note(path)
        return path


class Target:
    """Opens what the options ask for, and closes what it opened."""

    def __init__(self, options) -> None:
        self._options = options
        self._own = None

    def __enter__(self):
        from pathlib import Path

        from ._pdf import Allowance

        # One for everything that is saved at once: mails can hold mails.
        allowance = Allowance()
        path, archive = self._options.get("customPath", ""), self._options.get("zip")
        if not archive:
            return Folder(Path.cwd() / path, allowance)
        if isinstance(archive, (str, os.PathLike)):
            import zipfile

            archive = self._own = zipfile.ZipFile(archive, "a")
        return Place(_Archive(archive), Path(path), allowance)

    def __exit__(self, *_) -> None:
        if self._own is not None:
            self._own.close()
