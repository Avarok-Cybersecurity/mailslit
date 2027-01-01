# 09: Command line

`python -m extract_msg` and the script `extract_msg`. Cases: `cases/cli-*.json`, run by `tools/runcli.py`. What the options do
to the output is in 06 and 07; here is how they are read and what the program prints.

## 1. Options

`extract_msg [options] msg [msg ...]` or `extract_msg [options] -s`. Parsing follows Python's `argparse`: long options may be
shortened while unambiguous, `--opt value` and `--opt=value` both work, `--` ends the options, the last of a repeated option
wins. There is no `--version` and no `--validate`.

| Option | Value | `save()` keyword or effect |
|---|---|---|
| `msg` | one or more paths | |
| `-s`, `--stdin` | | reads one file from standard input |
| `-h`, `--help` | | usage and option list on standard output, exit code 0 |
| `--use-content-id`, `--cid` | | `contentId` |
| `--json` | | `json` *(format)* |
| `--html` | | `html` *(format)* |
| `--pdf` | | `pdf` *(format)* |
| `--rtf` | | `rtf` *(format)* |
| `--raw` | | accepted *(format)* but **without effect**: the output is that of no format option |
| `--prepared-html` | | `preparedHtml`; no effect without `--html` |
| `--charset` | name, default `utf-8` | `charset` |
| `--allow-fallback` | | `allowFallback` |
| `--skip-body-not-found` | | `skipBodyNotFound` |
| `--ignore-rtfde` | | opens with the error behaviour `RTFDE` (05) |
| `--wk-path` | path | `wkPath` |
| `--wk-options` | zero or more words | `wkOptions`; `+x` stands for `-x`, `++x` for `--x`. Takes every word up to the next option, so file names go before it or after `--` |
| `--wk-allow-external-files` | | lets the PDF program load external files |
| `--out` | folder | `customPath`; created with its parents; default the current folder |
| `--out-name` | name | `customFilename`; exactly one message |
| `--use-filename` | | `useMsgFilename` |
| `--zip` | path | one archive for all messages; `--out` then is a folder inside it |
| `--save-header` | | `saveHeader` |
| `--attachments-only` | | `attachmentsOnly` |
| `--no-folders` | | attachments directly into `--out`; needs `--attachments-only` |
| `--skip-hidden`, `--skip-embedded`, `--extract-embedded`, `--overwrite-existing` | | `skipHidden`, `skipEmbedded`, `extractEmbedded`, `overwriteExisting` |
| `--skip-not-implemented`, `--skip-ni` | | opens with `ATTACH_NOT_IMPLEMENTED` and saves the rest |
| `--glob`, `--wildcard` | | expands wildcards in every `msg` |
| `--dump-stdout` | | prints `body`, saves nothing |
| `--progress` | | prints `Saving file "NAME"...` before each file, also with `--dump-stdout` |
| `-v`, `--verbose` | repeatable | section 5 |
| `--file-logging`, `--log`, `--config` | `--log` and `--config` take a path | section 5 |

## 2. Combinations that are refused

| Combination | Message | Exit |
|---|---|---|
| neither `msg` nor `-s` | `extract_msg: error: one of the arguments -s/--stdin msg is required` | 2 |
| `-s` with `msg` | `… error: argument msg: not allowed with argument -s/--stdin` | 2 |
| two of `--json`, `--html`, `--pdf`, `--raw`, `--rtf` | `… error: argument --rtf: not allowed with argument --html` (the later names the earlier) | 2 |
| `--out-name` with `--glob` | `… error: argument --glob/--wildcard: not allowed with argument --out-name` | 2 |
| unknown option | `… error: unrecognized arguments: --nope` | 2 |
| option without its value | `… error: argument --out: expected one argument` | 2 |
| `--no-folders` without `--attachments-only` | `ValueError: --no-folders requires the --attachments-only option.` | 1 |
| `--no-folders` with `--out-name` | `IncompatibleOptionsError: --out-name is not compatible with --no-folders.` | 1 |
| `--out-name` with two or more files | `IncompatibleOptionsError: --out-name is not supported when saving multiple MSG files.` | 1 |
| `--glob` that finds nothing | `ValueError: Could not find any MSG files using the specified wildcards.` | 1 |

Exit code 2: usage and message on standard error. Exit code 1: a Python traceback on standard error whose last line is the class
(with its module) and the message. In the case files `<traceback>` stands for the traceback. An implementation needs only the message and the code.

## 3. Messages one after the other

- Files are handled in the order given. A file that fails does **not** stop the run and does **not** change the exit code: it
  stays **0**, also when every file failed.
- The report goes to **standard output**: `Error with file "NAME": `, the traceback, an empty line. `NAME` is the path as given;
  for standard input it is the Python form of all the bytes, which fills the terminal (`<bytes of the file>` in the cases).
- Before it a log line on level ERROR is printed when opening fails: `TIME - extract_msg.msg_classes.msg - ERROR - TEXT`.
- Without such a report the program prints nothing.
- What was written before the error stays, for example an empty `message.pdf` and the attachments when wkhtmltopdf is missing.

| Input | Class and message |
|---|---|
| missing file | `FileNotFoundError: [Errno 2] No such file or directory: 'missing.msg'` |
| folder | `IsADirectoryError: [Errno 21] Is a directory: 'd'` (macOS and Linux) |
| no compound file | `extract_msg.exceptions.InvalidFileFormatError: not an OLE2 structured storage file` |
| empty standard input | `ValueError: :param path: must be set and must not be empty.` |
| `-s --use-filename` | `ValueError: :param useMsgFilename: is only available if you are using an MSG file on the disk or have provided a filename.` |
| class `IPM` itself | `NotImplementedError: Saving is not yet supported for the MSGFile class.` |
| `--out-name x/y` | `ValueError: Invalid character found in customFilename. Must not contain any of the following characters: \/:*?"<>\|` |
| unsupported attachment without `--skip-ni` | `NotImplementedError: extract-msg does not support attachments of type afByReference. …`; nothing is saved |
| the format or the body is missing | the errors of 06 and 07 |

With `--skip-ni` the attachment is reported as a log record with a traceback, and the rest is saved.

**For a decision:** exit code 0 after errors, and errors on standard output, are what scripts see today. A different code would be
better practice but is a visible change.

## 4. Single options

- `--glob`: Python's `glob` rules (`*`, `?`, `[…]`), not recursive: `**` matches one folder level. A name without wildcards
  must exist, otherwise it counts as not found. Names keep the order of the arguments, within one pattern the order of the
  directory, unsorted. A file found twice is saved twice (`… (2)`).
- Without `--glob` a `*` is part of the name; on Unix the shell has expanded it.
- `--dump-stdout`: the plain text body and a line break for each file, nothing between files. Without a body: `None`. All save
  options are ignored, no file or folder is made. `MSGFile` without a body attribute is an error of section 3.
- `--use-filename`: the folder is the file name without extension. `--out-name` wins over it.
- `--zip`: opened once for the run; its folder must exist, else the run ends with exit code 1. An existing file is kept and added to,
  also if it is no archive. Members are `OUT/FOLDER/FILE`.
- `-s` with `--out-name` works.

## 5. Logging

| `-v` given | Lowest level shown |
|---|---|
| 0 times | ERROR |
| 1 | WARNING |
| 2 | INFO |
| 3 or more | DEBUG |

- Records go to standard output: `2024-01-02 03:04:05,678 - extract_msg.msg_classes.message_base - INFO - TEXT`.
- `--file-logging --log PATH` writes them to `PATH` too, in the same form, added to an existing file. The file is made even when it
  stays empty. Each record is there more than once: INFO twice, ERROR four times (several handlers write to one file); copying
  that serves nobody. `--file-logging` also acts as one `-v`. `--log` alone does nothing.
- `--file-logging` without a usable path (none given, and the built-in default folder missing; or the folder of `PATH` missing) prints
  `Failed to configure the logger. Did your installation get messed up?` and `Unable to configure handler 'developer_file_handler'`
  on standard output and goes on without logging.
- `--config PATH`: a JSON file in the form of Python's `logging.config.dictConfig`. A missing file is ignored without a word and
  the built-in configuration is used. Broken JSON (`json.decoder.JSONDecodeError`) or a folder (`IsADirectoryError`) ends the run with
  exit code 1. The level by `-v` is applied on top: with a configuration for INFO and no `-v` nothing is shown.
- Handlers of the configuration that write to a file are used only with `--file-logging`; `--log` replaces their file name.
- The environment variable `EXTRACT_MSG_LOG_CFG` holds a path like `--config` and wins over it.

The same setup is public as `extract_msg.utils.setupLogging(defaultPath=None, defaultLevel=30, logfile=None,
enableFileLogging=False, env_key='EXTRACT_MSG_LOG_CFG')`, which returns `True` when a configuration was found and applied. The
parser is `utils.getCommandArgs(args)`; it returns the `argparse.Namespace`. The program is `extract_msg.__main__.main()`.
Texts of log records are not part of this specification, apart from those in the cases.

## 6. Help text

`-h` prints the usage, a description, the address of the project and one text per option. These texts are not recorded: an
implementation writes its own. The usage block in the cases with exit code 2 shows the options in the original's order; compare only its
last line.
