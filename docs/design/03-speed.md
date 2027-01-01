# 3. Speed

Where extract-msg 0.60.2 spends its time on a mail whose HTML is wrapped in RTF: nearly all of it
goes into getting the HTML back. RTFDE parses the whole RTF with a general grammar and builds a tree of
Python objects; a body of 40 KB takes about a quarter of a second.

The specification of the wrapping ([MS-OXRTFEX]) needs no tree. What a reader has to remember is one record
per open group, so one pass is enough, and the HTML is written while the RTF is read. That step
went from hundreds of milliseconds to tens of microseconds, and no longer shows.

What is left of the time of a small mail is creating Python objects and reading the file from disk.

Version 0.1 gave signed mails to the MIME parser of Python's standard library, as extract-msg does, and gained little there.
Version 0.2 has a reader of its own, in `crates/mailslit/src/mime`. It finds the parts in one pass and decodes only what is asked for.

For a PDF file extract-msg starts wkhtmltopdf, a browser engine, once for every mail. mailslit draws in the same process;
what takes time there is packing pictures.

Importing extract-msg loads its 21 dependencies. mailslit loads one extension module and its own files.
Version 0.2 has more of them than 0.1 and starts about 16 ms later; what only saving needs is loaded when it is used.
