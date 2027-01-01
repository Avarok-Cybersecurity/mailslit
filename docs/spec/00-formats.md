# 00. The file formats and who specifies them

The container, the properties, the compression and the RTF extensions are specified by Microsoft in public
documents. Where a chapter of this directory is silent, these documents decide.

| Part | Document | Version read |
|---|---|---|
| Compound file: header, FAT, mini FAT, directory | [MS-CFB] Compound File Binary File Format | 23 April 2024 |
| Storages and streams of a message, property streams, named properties | [MS-OXMSG] Outlook Item (.msg) File Format | 20 May 2025, v18.0 |
| Meaning of message and attachment properties | [MS-OXCMSG] Message and Attachment Object Protocol | 20 May 2025 |
| Property types | [MS-OXCDATA] Data Structures, section 2.11.1 | current page |
| Property names and numbers | [MS-OXPROPS] Exchange Server Protocols Master Property List | 20 May 2025 |
| Compressed RTF | [MS-OXRTFCP] Rich Text Format (RTF) Compression Algorithm | 20 May 2025 |
| HTML and plain text inside RTF | [MS-OXRTFEX] Rich Text Format (RTF) Extensions Algorithm | 20 May 2025 |
| RTF itself | [MSFT-RTF] Rich Text Format Specification 1.9.1 | March 2008, as [MS-OXRTFEX] refers to it |

All of them are at <https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/> and, for [MS-CFB],
<https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-cfb/>.

The other chapters describe what extract-msg 0.60.2 makes of such a file, seen from outside: its public names,
its values, its errors. They were written by a separate author, who is not the implementer; `SOURCES.md` lists
what that author used.
