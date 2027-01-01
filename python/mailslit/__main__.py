"""``python -m mailslit``: saves messages from the command line."""

from __future__ import annotations

import glob
import logging
import sys
import traceback
import warnings
import zipfile
from contextlib import nullcontext
from pathlib import Path
from typing import Any

from . import openMsg
from .enums import ErrorBehavior
from .exceptions import IncompatibleOptionsError
from .utils import getCommandArgs, setupLogging

_LEVELS = (logging.ERROR, logging.WARNING, logging.INFO, logging.DEBUG)
_log = logging.getLogger("mailslit")


def _check(args):
    if args.no_folders and not args.attachments_only:
        raise ValueError("--no-folders requires the --attachments-only option.")
    if args.no_folders and args.out_name:
        raise IncompatibleOptionsError("--out-name is not compatible with --no-folders.")
    if args.out_name and len(args.msgs) > 1:
        raise IncompatibleOptionsError(
            "--out-name is not supported when saving multiple MSG files."
        )


def _sources(args):
    """Name and source of every message."""
    if args.stdin:
        return [("the standard input", sys.stdin.buffer.read())]
    if not args.glob:
        return [(name, name) for name in args.msgs]
    found = [name for pattern in args.msgs for name in glob.glob(pattern)]
    if not found:
        raise ValueError("Could not find any MSG files using the specified wildcards.")
    return [(name, name) for name in found]


def _opening(args):
    behavior = ErrorBehavior.THROW
    if args.ignore_rtfde:
        behavior |= ErrorBehavior.RTFDE
    if args.skip_not_implemented:
        behavior |= ErrorBehavior.ATTACH_NOT_IMPLEMENTED
    return {"errorBehavior": behavior}


def _saving(args, archive):
    wk = {"wkPath": args.wk_path, "wkOptions": _wk_options(args)}
    return {
        "customPath": args.out_path or "",
        "customFilename": args.out_name,
        "zip": archive,
        "contentId": args.cid,
        "json": args.json,
        "html": args.html,
        "pdf": args.pdf,
        "rtf": args.rtf,
        "preparedHtml": args.prepared_html,
        "charset": args.charset,
        "allowFallback": args.allow_fallback,
        "skipBodyNotFound": args.skip_body_not_found,
        "useMsgFilename": args.use_filename,
        "saveHeader": args.save_header,
        "attachmentsOnly": args.attachments_only,
        "skipHidden": args.skip_hidden,
        "skipEmbedded": args.skip_embedded,
        "extractEmbedded": args.extract_embedded,
        "overwriteExisting": args.overwrite_existing,
        "skipNotImplemented": args.skip_not_implemented,
        **{name: value for name, value in wk.items() if value},
    }


def _wk_options(args):
    """``+`` stands for ``-``, which would begin an option of this program."""
    given = [option.replace("+", "-", 2) if option[:1] == "+" else option
             for option in args.wk_options or ()]  # fmt: skip
    return [*given, *(["--enable-local-file-access"] if args.wk_external else [])]


def _handle(args, source, options):
    try:
        message = openMsg(source, **_opening(args))
    except Exception as error:
        _log.error("%s", error)
        raise
    with message:
        if args.dump_stdout:
            print(message.body)
        elif args.no_folders:
            if args.out_path and not args.zip:
                Path(args.out_path).mkdir(parents=True, exist_ok=True)
            message.saveAttachments(**options)
        else:
            message.save(**options)


def _warn(message, *_):
    print(f"mailslit: {message}", file=sys.stderr)


def main(argv: list[str] | None = None) -> None:
    """Saves every message. One that fails is reported and does not stop the others."""
    args = getCommandArgs(argv)
    level = _LEVELS[min(args.verbose + args.file_logging, len(_LEVELS) - 1)]
    setupLogging(args.config_path, level, args.log, args.file_logging)
    _check(args)
    sources = _sources(args)
    archive: Any = nullcontext()
    if args.zip and not args.dump_stdout:
        archive = zipfile.ZipFile(args.zip, "a", zipfile.ZIP_DEFLATED)
    with warnings.catch_warnings(), archive as opened:
        warnings.simplefilter("always")
        warnings.showwarning = _warn
        options = _saving(args, opened)
        for name, source in sources:
            if args.progress:
                print(f'Saving file "{name}"...')
            try:
                _handle(args, source, options)
            except Exception:
                print(f'Error with file "{name}": {traceback.format_exc()}')


if __name__ == "__main__":
    main()
