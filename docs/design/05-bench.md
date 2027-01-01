# 5. Benchmarks

`bench/drive.py` runs both packages on the same mails, each in processes of its own:

1. The mails are the 181 files that `compat/fetch.py` downloads. Files that one of the packages refuses
   are left out of the timing and counted in the result.
2. A process imports one package and reads every mail from disk three times after a first
   time that does not count: subject, people, date, identifier, both bodies, and the names and bytes
   of all attachments. The fastest of the three counts.
3. Five such processes per package, taking turns. The median of the five counts.
4. Every process also hashes what it read. The driver stops when the two packages read something
   different, except in the mails that `docs/COMPAT.md` names.

"One mail from the start" is a whole process: Python starts, imports the package, reads one mail and
ends. That is what a script or a job on a queue pays.

Saving is measured like reading: every mail is saved as HTML with its attachments into an empty folder, and both packages have to
write the same files. For PDF files each mail is drawn once in one process, because extract-msg starts the program
wkhtmltopdf each time and its time does not change much. Both make a file; the pages do not look the same.

python-oxmsg (MIT) is measured next to both on what it offers: subject, sender, date, plain text and
attachments. It does not get HTML out of RTF.

The mails are grouped by what the file holds, because that decides the time:

| Group | The file holds |
|---|---|
| HTML in RTF | compressed RTF that wraps HTML, and no HTML of its own |
| HTML | a stream with the HTML |
| RTF or text | neither |
| signed | a MIME message in one attachment |

Saving and PDF files have lines of their own for every mail.

Results are JSON lines in `bench/results/`, one per package and group and one per package and mail. The
charts and the table in the README are made from them by `scripts/bench-charts.mjs`, and CI checks that they agree.
