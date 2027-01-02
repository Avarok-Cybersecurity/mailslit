# Should you replace extract-msg with mailslit?

Probably not, if extract-msg does what you need and its licence suits you. It is maintained: three releases
in the last week of 2026 alone. It reads more kinds of Outlook items than anything else for Python, with
the fields of contacts, tasks and meetings, and it can save a mail as HTML, PDF or JSON. Years of use stand behind that.

If you only want subject, plain text and attachments, look at [python-oxmsg](https://github.com/scanny/python-oxmsg)
first. It is MIT, small, and made by the author of python-docx.

mailslit is for the case where you need what extract-msg does, the HTML of the mail above all, or mails as PDF, and
you cannot use the GPL, or don't want 21 packages and a browser engine for it.

The licence first. extract-msg is under the GPL-3.0. On the usual reading, whoever distributes a program that imports it has to offer that program's
source under the same terms. For many projects that is fine, and it is what its authors chose. For others it is the
end of the conversation. In 2024 a maker of medical records software [asked for a looser licence](https://github.com/TeamMsgExtractor/msg-extractor/issues/431).
The maintainer answered that every contributor would have to agree, and that this would almost certainly be infeasible, because
some of them cannot be reached. That was a friendly and honest answer. It also means that the licence will most likely stay.

mailslit is MIT or Apache-2.0. Reading, saving and the command line work under the same names:

```diff
- import extract_msg
+ import mailslit as extract_msg
```

```diff
- extract-msg==0.60.2
+ mailslit==0.2.1
```

The pin is exact, so no later version reaches you before you choose it.

The second reason is the number of packages. extract-msg brings [21 others](DEPENDENCIES.md), among them a cryptography
library and a window toolkit. mailslit brings none; four Rust crates are compiled into it, all for the
connection to Python. Mails come from strangers, so the code that opens them is a place to keep small.

The third is PDF. extract-msg hands the page to wkhtmltopdf, a program that has to be installed and whose
[repository](https://github.com/wkhtmltopdf/wkhtmltopdf) is archived. mailslit draws the page itself, and never fetches anything that the mail links to.

## The case against, as strong as I can make it

**"It's brand new."** This is the best objection, and my word is no answer to it. Comparisons are. Both packages read 181 test
mails of fourteen public projects on every change, and every property of every item is compared: 142,778 values. Both save them in
eleven ways, and every file is compared. On top of that come more than 2,000 cases recorded from extract-msg. Where the two differ, it is [written down](COMPAT.md). If something is still wrong for you, going back is
the same two lines.

**"The GPL doesn't bother me. My program runs on a server."** Then it may not concern you. The GPL asks for
something when a program is passed on, and a web service usually isn't. Stay, or look at the other reasons.

**"Nobody waits for one mail."** True. A mail whose HTML is inside RTF takes extract-msg about a fifth of a second in these tests. For a
mailbox of a hundred thousand of them, that adds up to hours, and the [table](../README.md#benchmarks) has the numbers, also
the mail that gains least.

**"Another package from a stranger is a supply-chain risk."** A fair worry, and the reason for the exact pin and the short list. The reader has
no `unsafe` code. PyPI accepts new versions only from the public release workflow. You still have to trust someone. This
leaves fewer of them.

**"A PDF writer of your own? Browsers need millions of lines for that."** They do, and the pages show it: words stand in other
places than wkhtmltopdf puts them, and some CSS is ignored. [What is drawn and what is not](COMPAT.md#pdf) has its own table. Mails use
little of CSS, because other mail programs ignore the rest too. If a page has to look exactly like a browser's, use a browser.

**"Few dependencies only means that you wrote the risky parts yourself."** Yes. They are written in safe Rust, they are fuzzed on every
change, and size, depth and length have limits. A damaged file gives an exception.

**"Why not just contribute to extract-msg?"** A fix belongs there, and this is not one. A pull request can't
change the licence: 25 people have contributed, and those whose code is in it would have to agree. And a different core in a different
language replaces most of the package. Nobody should have to review that, and saying no would be right.

A separate package asks nothing of anyone. extract-msg stays as it is.

**"One maintainer. What if you stop?"** That can happen. The licence lets anyone continue, and the names are
extract-msg's, so the way back stays short.

## So, should you?

- You distribute a program that is not GPL, and it reads `.msg` files: try it, and keep it if your own tests agree.
- You read many mails, or want fewer packages: compare `pip list` and the time before and after.
- You need the PDF to look like a browser's, or pictures of business cards: stay with extract-msg.
- You run it in production today and nothing bothers you: wait until mailslit is older.
- You need only text and attachments: python-oxmsg may be enough.

Thanks to Destiny Peterson, Matthew Walker and everyone who contributed to extract-msg and RTFDE. Years of odd mails are in the
behaviour that mailslit is measured against.
