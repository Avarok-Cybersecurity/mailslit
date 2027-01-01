"""The options of the command line, and the setup of its log."""

from __future__ import annotations

import argparse
import json
import logging
import logging.config
import os
import sys
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Sequence
    from typing import Any

_LINE = "%(asctime)s - %(name)s - %(levelname)s - %(message)s"


def _parser():
    parser = argparse.ArgumentParser(
        prog="mailslit",
        description="Saves Outlook .msg files as text, HTML, RTF, JSON or PDF, with everything "
        "that is attached to them. Each message gets a folder of its own.",
        epilog="https://github.com/Avarok-Cybersecurity/mailslit",
    )

    def switch(*names, to=parser, **more):
        to.add_argument(*names, action="store_true", **more)

    switch("--use-content-id", "--cid", dest="cid", help="name attachments by their content id")
    formats = parser.add_mutually_exclusive_group()
    switch("--json", to=formats, help="save the message as JSON")
    switch("--file-logging", dest="file_logging", help="write the log to a file too")
    parser.add_argument(
        "-v", "--verbose", action="count", default=0, help="log more; can be given several times"
    )
    parser.add_argument("--log", metavar="FILE", help="the file for --file-logging")
    parser.add_argument(
        "--config", dest="config_path", metavar="FILE", help="a logging configuration, as JSON"
    )
    parser.add_argument("--out", dest="out_path", metavar="FOLDER", help="where to save")
    switch("--use-filename", dest="use_filename", help="name the folder like the file")
    switch("--dump-stdout", dest="dump_stdout", help="print the text and save nothing")
    switch("--html", to=formats, help="save the message as HTML")
    switch("--pdf", to=formats, help="save the message as PDF")
    parser.add_argument("--wk-path", dest="wk_path", metavar="FILE", help="not needed: see --pdf")
    switch("--wk-allow-external-files", dest="wk_external", help="not needed: see --pdf")
    parser.add_argument("--wk-options", dest="wk_options", nargs="*", help="not needed: see --pdf")
    switch("--prepared-html", dest="prepared_html", help="with --html: put pictures into the file")
    parser.add_argument("--charset", default="utf-8", help="the encoding for --prepared-html")
    switch("--raw", to=formats, help="accepted, without effect; in Python, saveRaw() does it")
    switch("--rtf", to=formats, help="save the message as RTF")
    switch("--allow-fallback", dest="allow_fallback", help="take another format if one is missing")
    switch("--skip-body-not-found", dest="skip_body_not_found", help="save without a body then")
    parser.add_argument("--zip", metavar="FILE", help="save everything into one archive")
    switch("--save-header", dest="save_header", help="save the headers of the mail too")
    switch("--attachments-only", dest="attachments_only", help="save attachments, not the message")
    switch("--skip-hidden", dest="skip_hidden", help="leave out hidden attachments")
    switch("--no-folders", dest="no_folders", help="with --attachments-only: all in one folder")
    switch("--skip-embedded", dest="skip_embedded", help="leave out attached messages")
    switch("--extract-embedded", dest="extract_embedded", help="save attached messages as .msg")
    switch("--overwrite-existing", dest="overwrite_existing", help="replace files that exist")
    switch(
        "--skip-not-implemented",
        "--skip-ni",
        dest="skip_not_implemented",
        help="leave out attachments that cannot be read, instead of stopping",
    )
    names = parser.add_mutually_exclusive_group()
    names.add_argument("--out-name", dest="out_name", metavar="NAME", help="name of the folder")
    switch("--glob", "--wildcard", to=names, dest="glob", help="expand * and ? in the file names")
    switch("--ignore-rtfde", dest="ignore_rtfde", help="go on when RTF cannot be read")
    switch("--progress", help="print the name of each file before it is read")
    files = parser.add_mutually_exclusive_group(required=True)
    switch("-s", "--stdin", to=files, help="read one message from the standard input")
    files.add_argument("msgs", metavar="msg", nargs="*", default=[], help="the files")
    return parser


def getCommandArgs(args: Sequence[str] | None = None) -> argparse.Namespace:
    """The options on a command line, or the end of the program with a message."""
    return _parser().parse_args(args)


def _built_in(level):
    handlers: dict[str, Any] = {
        "console": {
            "class": "logging.StreamHandler",
            "level": level,
            "formatter": "line",
            "stream": "ext://sys.stdout",
        },
        "file": {"class": "logging.FileHandler", "formatter": "line", "encoding": "utf-8"},
    }
    return {
        "version": 1,
        "disable_existing_loggers": False,
        "formatters": {"line": {"format": _LINE}},
        "handlers": handlers,
        "root": {"level": level, "handlers": ["console", "file"]},
    }


def _without(config, dropped):
    """The configuration without some of its handlers."""
    config["handlers"] = {
        name: handler for name, handler in config["handlers"].items() if name not in dropped
    }
    for logger in (config.get("root", {}), *config.get("loggers", {}).values()):
        logger["handlers"] = [n for n in logger.get("handlers", []) if n not in dropped]


def setupLogging(
    defaultPath: str | None = None,
    defaultLevel: int = logging.WARNING,
    logfile: str | None = None,
    enableFileLogging: bool = False,
    env_key: str = "EXTRACT_MSG_LOG_CFG",
) -> bool:
    """Sets up the log of a program and tells whether that worked.

    The configuration is that of ``logging.config.dictConfig``, in a JSON file that the environment
    variable or ``defaultPath`` names. Without one, records are written to the standard output.
    """
    path = os.environ.get(env_key) or defaultPath
    config = _built_in(defaultLevel)
    if path and os.path.exists(path):
        with open(path, encoding="utf-8") as file:
            config = json.load(file)
    handlers = config.setdefault("handlers", {})
    to_files = [name for name, handler in handlers.items() if "File" in handler.get("class", "")]
    if enableFileLogging:
        for name in to_files:
            handlers[name].update({"filename": logfile} if logfile else {})
            if "filename" not in handlers[name]:
                print("There is no file for the log: --log names one.", file=sys.stderr)
                return False
    else:
        _without(config, to_files)
    try:
        logging.config.dictConfig(config)
    except ValueError as error:
        print(f"The log could not be set up: {error.__cause__ or error}", file=sys.stderr)
        return False
    logging.getLogger().setLevel(defaultLevel)
    return True
