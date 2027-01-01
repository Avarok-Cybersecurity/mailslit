# 08c: Task, task request, journal, post, note

Table notation: 08a, section 1. All derive from `MessageBase`; section 2 of 08a applies. Cases: `items-properties-other-*`,
`items-absent-*`, `items-other-*`.

## 1. `Task` (`IPM.Task`)

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `percentComplete` | Task:8102 0005 | float | `0.0` |
| `taskAcceptanceState` | Task:812A 0003 | enum `TaskAcceptance` |  |
| `taskAccepted` | Task:8108 000B | bool | `False` |
| `taskActualEffort` | Task:8110 0003 | int |  |
| `taskAssigner` | Task:8121 001F | str |  |
| `taskAssigners` | Task:8117 0102 | bytes |  |
| `taskComplete` | Task:811C 000B | bool | `False` |
| `taskCustomFlags` | Task:8139 0003 | int |  |
| `taskDateCompleted` | Task:810F 0040 | datetime |  |
| `taskDeadOccurrence` | Task:8109 000B | bool | `False` |
| `taskDueDate` | Task:8105 0040 | datetime |  |
| `taskEstimatedEffort` | Task:8111 0003 | int |  |
| `taskFCreator` | Task:811E 000B | bool | `False` |
| `taskFFixOffline` | Task:812C 000B | bool | `False` |
| `taskFRecurring` | Task:8126 000B | bool | `False` |
| `taskGlobalID` | Com:8519 0102 | bytes |  |
| `taskHistory` | Task:811A 0003 | enum `TaskHistory` |  |
| `taskLastDelegate` | Task:8125 001F | str |  |
| `taskLastUpdate` | Task:8115 0040 | datetime |  |
| `taskLastUser` | Task:8122 001F | str |  |
| `taskMode` | Com:8518 0003 | enum `TaskMode` |  |
| `taskMultipleRecipients` | Task:8120 0003 | flags `TaskMultipleRecipients` |  |
| `taskNoCompute` | Task:8124 000B | bool |  |
| `taskOrdinal` | Task:8123 0003 | int |  |
| `taskOwner` | Task:811F 001F | str |  |
| `taskOwnership` | Task:8129 0003 | enum `TaskOwnership` |  |
| `taskRecurrence` | Task:8116 0102 | `RecurrencePattern` |  |
| `taskResetReminder` | Task:8107 000B | bool | `False` |
| `taskRole` | Task:8127 001F | str |  |
| `taskStartDate` | Task:8104 0040 | datetime |  |
| `taskState` | Task:8113 0003 | enum `TaskState` |  |
| `taskStatus` | Task:8101 0003 | enum `TaskStatus` |  |
| `taskStatusOnComplete` | Task:8119 000B | bool | `False` |
| `taskUpdates` | Task:811B 000B | bool | `False` |
| `taskVersion` | Task:8112 0003 | int |  |
| `teamTask` | Task:8103 000B | bool |  |

`taskNoCompute` and `teamTask` give `None`, not `False`, when absent.

| Group | Label | Value |
|---|---|---|
| `-basic info-` | `Subject` | `subject` |
| `-status-` | `Status` | `NOT_STARTED` `Not Started`, `IN_PROGRESS` `In Progress`, `COMPLETE` `Completed`, `WAITING_ON_OTHER` `Waiting on someone else`, `DEFERRED` `Deferred`; absent `None` |
| | `Percent Complete` | `percentComplete` as a whole percentage in Python's `.0%` form (0.125 gives `12%`, 0.335 `34%`, 1.5 `150%`); absent `0%` |
| | `Date Completed` | `taskDateCompleted` by `dateFormat` |
| `-work-` | `Total Work`, `Actual Work` | `taskEstimatedEffort`, `taskActualEffort` as `N minutes`, also `1 minutes` and never in hours; absent `0 minutes` |
| `-owner-` | `Owner` | `taskOwner` |
| `-importance-` | `Importance` | `importanceString` |

Start and due date are not printed. `getJson()`: `subject`, `status`, `percentComplete`, `dateCompleted`, `totalWork`,
`actualWork`, `owner`, `importance`, with the texts of the table. **The body is missing.**

## 2. `TaskRequest` (`IPM.TaskRequest` and below)

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `processed` | 7D01 000B | bool | `False` |
| `taskMode` | Com:8518 0003 | enum `TaskMode` | |
| `taskRequestType` | message class | always `None`, whatever the class says (`.Accept`, `.Decline`, `.Update` too) | |
| `taskObject` | attachments | the first **attachment object** (not the message) that embeds a `Task`; its `data` is the task | raises `StandardViolationError("Task object not found on TaskRequest object.")`, also when another kind of message is embedded |

- `headerFormatProperties` is `None`: no header lines, `message.txt` is the body alone. `getJson()` is that of an ordinary message.
- `save()` saves the embedded task as any embedded message (`items-other-026`).

## 3. `Journal` (`IPM.Activity`)

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `companies` | Com:8539 101F | list of str |  |
| `logDocumentPosted` | Log:8711 000B | bool | `False` |
| `logDocumentPrinted` | Log:870E 000B | bool | `False` |
| `logDocumentRouted` | Log:8710 000B | bool | `False` |
| `logDocumentSaved` | Log:870F 000B | bool | `False` |
| `logDuration` | Log:8707 0003 | int | `0` |
| `logEnd` | Log:8708 0040 | datetime |  |
| `logFlags` | Log:870C 0003 | flags `LogFlags` | `LogFlags(0)` |
| `logStart` | Log:8706 0040 | datetime |  |
| `logType` | Log:8700 001F | str |  |
| `logTypeDesc` | Log:8712 001F | str |  |

`logFlags` absent is the empty flag set.
**Defect:** `headerFormatProperties`, `getJson()`, `getSaveBody()`, `getSaveHtmlBody()` and `save()` raise
`AttributeError("'Journal' object has no attribute 'duration'")`; an empty `message.txt` stays behind. The fix is obvious
(`logDuration`), the intended labels cannot be observed.

## 4. `Post` (`IPM.Post`)

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `conversation` | 0070 001F | str |  |

| Group | Label = attribute |
|---|---|
| `-main details-` | `From` sender, `Posted At` date (`datetimeFormat`), `Conversation` conversation |
| `-subject-` | `Subject` subject |
| `-importance-` | `Importance` importanceString |

`getJson()`: `from`, `subject`, `date`, `conversation`, `body`. With no value at all `getSaveBody()` raises
`IndexError("list index out of range")`.

## 5. `StickyNote` (`IPM.StickyNote`)

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `noteColor` | Note:8B00 0003 | enum `NoteColor` |  |
| `noteHeight` | Note:8B03 0003 | int |  |
| `noteWidth` | Note:8B02 0003 | int |  |
| `noteX` | Note:8B02 0003 | int. See "Known defects" |  |
| `noteY` | Note:8B02 0003 | int. See "Known defects" |  |

- **Defect:** `noteX` and `noteY` read 8B02, the width. By [MS-OXPROPS] they are 8B04 and 8B05 (`items-other-034`).
- `headerFormatProperties` is `None`: files hold the body alone.
- `getJson()`: `subject`, `date`, `body`, `height`, `width`, `color`; the colour is the member name in lower case or `null`.

## 6. Signed mail

`MessageSigned` (`IPM.Note.SMIME…`, see 01) has the attributes of an ordinary message; how its parts are unpacked is in 05.
Nothing is added here.
