# 3. Speed

Where extract-msg 0.60.2 spends its time on a mail whose HTML is wrapped in RTF: nearly all of it
goes into getting the HTML back. RTFDE parses the whole RTF with a general grammar and builds a tree of
Python objects; a body of 40 KB takes about a quarter of a second.

The specification of the wrapping ([MS-OXRTFEX]) needs no tree. What a reader has to remember is one record
per open group, so one pass is enough, and the HTML is written while the RTF is read. That step
went from hundreds of milliseconds to tens of microseconds, and no longer shows.

What is left of the time of a small mail is creating Python objects and reading the file from disk. What
is left of a large signed mail is the MIME parser of Python's standard library, which both packages use;
there the gain is smallest.

Importing extract-msg loads its 21 dependencies. mailslit loads one extension module and its own files.
